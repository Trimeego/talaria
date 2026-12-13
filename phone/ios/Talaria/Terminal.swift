import SwiftUI
import UIKit

struct Grid: Equatable { var cols: UInt16, rows: UInt16, cw: UInt16, ch: UInt16 }

/// One of the Mac's terminals at this phone's size, on a connection of its own.
@MainActor @Observable final class Live {
    enum State: Equatable { case joining, live, lost(String), ended }
    var state = State.joining
    /// The Mac took it back: it is shown at the Mac's size until it is used here.
    var elsewhere = false
    let pane: String
    @ObservationIgnored var mine: Grid?
    @ObservationIgnored private(set) var grid: Grid?
    @ObservationIgnored var changed: () -> Void = {}
    @ObservationIgnored private var core: UnsafeMutableRawPointer?
    @ObservationIgnored private var fd: Int32 = -1
    @ObservationIgnored private var run = 0
    /// A redraw due when a frame the program left open has held the screen a second.
    @ObservationIgnored private var holdUntil: Task<Void, Never>?
    @ObservationIgnored private let out = DispatchQueue(label: "talaria.terminal.out")

    init(_ pane: String) { self.pane = pane }
    deinit { if let core { core_free(core) } }

    func fit(_ g: Grid, _ pairing: Pairing?) {
        guard g != mine else { return }
        mine = g
        if fd >= 0 { if !elsewhere { size(g); resize() } } else { connect(pairing) }
    }
    private func size(_ g: Grid) {
        grid = g
        if let core { core_resize(core, g.cols, g.rows, g.cw, g.ch) } else { core = core_new(g.cols, g.rows) }
        changed()
    }
    func leave() {
        run += 1
        if fd >= 0 { shutdown(fd, SHUT_RDWR) }
        fd = -1
        if state == .live { state = .joining }
    }
    func connect(_ pairing: Pairing?) {
        guard let pairing, let g = mine, fd < 0, state != .ended else { return }
        run += 1
        let r = run
        state = .joining
        elsewhere = false
        size(g)
        let hello = Wire.json(["v": 1, "token": pairing.token, "terminal": pane, "cols": g.cols, "rows": g.rows])
        let later = { (f: @escaping @MainActor (Live) -> Void) in DispatchQueue.main.async { [weak self] in MainActor.assumeIsolated { if let self, self.run == r { f(self) } } } }
        DispatchQueue.global(qos: .userInitiated).async {
            guard let c = Wire.dial(pairing.address) else { return later { $0.state = .lost("Can't reach your Mac.") } }
            let reader = Wire.Reader(c)
            guard Wire.write(c, hello), let l = reader.line(), let v = (try? JSONSerialization.jsonObject(with: l)) as? [String: Any] else { close(c); return later { $0.state = .lost("Can't reach your Mac.") } }
            guard v["ok"] as? Bool == true else {
                close(c)
                let why = v["error"] as? String ?? "That terminal is not available."
                return later { $0.state = .lost(why) }
            }
            // Left before it was through: it must not stay open.
            DispatchQueue.main.sync { [weak self] in MainActor.assumeIsolated { if let self, self.run == r { self.fd = c; self.state = .live } else { shutdown(c, SHUT_RDWR) } } }
            var first = true
            while let h = reader.bytes(5) {
                let n = h.dropFirst().reduce(0) { $0 << 8 | Int($1) }
                guard n <= 16 << 20, let b = reader.bytes(n) else { break }
                let (kind, fresh) = (h[0], first)
                if kind == 0 { first = false }
                later { $0.frame(kind, b, fresh) }
                if kind == 1 { break }
            }
            close(c)
            later { $0.fd = -1; if $0.state != .ended { $0.state = .lost("The connection was lost.") } }
        }
    }
    private func frame(_ kind: UInt8, _ b: [UInt8], _ fresh: Bool) {
        switch kind {
        case 0:
            // The first bytes are a whole screen: they replace what was there.
            if fresh, let g = grid { core_free(core); core = core_new(g.cols, g.rows) }
            core_feed(core, b, b.count)
            // A frame sent in pieces is drawn once it is whole, not half of it over the last.
            if let core, core_holding(core) == 1 {
                if holdUntil == nil {
                    holdUntil = Task { [weak self] in
                        try? await Task.sleep(for: .seconds(1))
                        guard let self else { return }
                        self.holdUntil = nil
                        self.changed()
                    }
                }
            } else {
                holdUntil?.cancel()
                holdUntil = nil
                changed()
            }
        case 1: state = .ended
        case 2 where b.count >= 9:
            let v = stride(from: 0, to: 8, by: 2).map { UInt16(b[$0]) << 8 | UInt16(b[$0 + 1]) }
            elsewhere = b[8] == 0
            size(Grid(cols: v[0], rows: v[1], cw: v[2], ch: v[3]))
        default: break
        }
    }
    private func put(_ kind: UInt8, _ body: Data) {
        guard fd >= 0 else { return }
        let c = fd
        var d = Data([kind])
        withUnsafeBytes(of: UInt32(body.count).bigEndian) { d.append(contentsOf: $0) }
        d.append(body)
        out.async { _ = Wire.write(c, d) }
    }
    private func resize() {
        guard let g = mine else { return }
        var d = Data()
        for v in [g.cols, g.rows, g.cw, g.ch] { withUnsafeBytes(of: v.bigEndian) { d.append(contentsOf: $0) } }
        put(1, d)
    }
    /// Using it here brings it back to this phone's size.
    func bringBack() { if elsewhere, let g = mine { elsewhere = false; size(g); resize() } }
    func key(_ s: String) { bringBack(); core.map { _ = core_scroll($0, 1_000_000) }; put(0, Data(s.utf8)) }
    /// A message: its text as one paste when it has lines of its own, then Return by itself.
    func say(_ s: String) {
        let marked = s.contains("\n") && core.map { core_bracketed($0) == 1 } == true
        let plain = s.filter { $0 != "\u{1b}" }
        key(marked ? "\u{1b}[200~\(plain)\u{1b}[201~" : plain.replacingOccurrences(of: "\n", with: "\r"))
        Task { try? await Task.sleep(for: .milliseconds(120)); key("\r") }
    }
    func scroll(_ lines: Int) {
        guard let core, lines != 0 else { return }
        switch core_scroll(core, Int32(lines)) {
        case 1: put(0, Data(String(repeating: lines < 0 ? "\u{1b}[A" : "\u{1b}[B", count: abs(lines)).utf8))
        case 2: put(0, Data(String(repeating: lines < 0 ? "\u{1b}[<64;1;1M" : "\u{1b}[<65;1;1M", count: abs(lines)).utf8))
        default: changed()
        }
    }
    func rows() -> (cursor: [Int]?, rows: [[[Any]]]) {
        guard let core, let p = core_frame(core) else { return (nil, []) }
        defer { core_text_free(p) }
        let j = (try? JSONSerialization.jsonObject(with: Data(String(cString: p).utf8))) as? [String: Any]
        return (j?["cursor"] as? [Int], j?["rows"] as? [[[Any]]] ?? [])
    }
}

final class TerminalView: UIView, UIGestureRecognizerDelegate, UIKeyInput {
    private let live: Live
    private let pairing: () -> Pairing?
    /// What is typed straight into the terminal.
    var typed: (String) -> Void = { _ in }
    var hasText: Bool { true }
    func insertText(_ t: String) { typed(t == "\n" ? "\r" : t) }
    func deleteBackward() { typed("\u{7f}") }
    override var canBecomeFirstResponder: Bool { true }
    var autocorrectionType = UITextAutocorrectionType.no
    var autocapitalizationType = UITextAutocapitalizationType.none
    var spellCheckingType = UITextSpellCheckingType.no
    var smartQuotesType = UITextSmartQuotesType.no
    var smartDashesType = UITextSmartDashesType.no
    var inlinePredictionType = UITextInlinePredictionType.no
    private var keyboard = false
    private var held: CGFloat = 0
    private static func font(_ s: CGFloat, _ b: Bool = false) -> UIFont { UIFont(name: b ? "Menlo-Bold" : "Menlo", size: s)! }
    private static func cell(_ f: UIFont) -> CGSize { CGSize(width: ("M" as NSString).size(withAttributes: [.font: f]).width, height: ceil(f.lineHeight)) }

    init(_ live: Live, _ pairing: @escaping () -> Pairing?) {
        (self.live, self.pairing) = (live, pairing)
        super.init(frame: .zero)
        backgroundColor = UIColor(red: 7 / 255, green: 17 / 255, blue: 38 / 255, alpha: 1)
        contentMode = .redraw
        isAccessibilityElement = true
        accessibilityLabel = "Terminal"
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped)))
        let p = UIPanGestureRecognizer(target: self, action: #selector(panned))
        p.delegate = self
        addGestureRecognizer(p)
        let c = NotificationCenter.default
        c.addObserver(self, selector: #selector(up), name: UIResponder.keyboardWillShowNotification, object: nil)
        c.addObserver(self, selector: #selector(down), name: UIResponder.keyboardDidHideNotification, object: nil)
    }
    required init?(coder: NSCoder) { fatalError() }
    // The keyboard covers part of the terminal; it never changes the terminal's size.
    @objc private func up() { keyboard = true }
    @objc private func down() { keyboard = false; setNeedsLayout() }
    /// A tap types here; another puts the keyboard away.
    @objc func tapped() { live.bringBack(); if isFirstResponder { resignFirstResponder() } else { becomeFirstResponder() } }
    @objc private func panned(_ g: UIPanGestureRecognizer) {
        if g.state == .began { held = 0 }
        held += g.translation(in: self).y
        g.setTranslation(.zero, in: self)
        let h = Self.cell(Self.font(13)).height, n = Int(held / h)
        if n != 0 { held -= CGFloat(n) * h; live.scroll(-n) }
    }
    /// Dragging here scrolls; going back is a swipe from the edge.
    func gestureRecognizer(_ g: UIGestureRecognizer, shouldBeRequiredToFailBy other: UIGestureRecognizer) -> Bool {
        other is UIPanGestureRecognizer && !(other is UIScreenEdgePanGestureRecognizer) && g.location(in: self).x > 28
    }
    override func layoutSubviews() {
        super.layoutSubviews()
        let c = Self.cell(Self.font(13))
        setNeedsDisplay()
        guard !keyboard, bounds.width > 60, bounds.height > 60 else { return }
        live.fit(Grid(cols: UInt16((bounds.width - 16) / c.width), rows: UInt16((bounds.height - 8) / c.height), cw: UInt16(c.width), ch: UInt16(c.height)), pairing())
    }
    override func draw(_ rect: CGRect) {
        let (cursor, rows) = live.rows()
        // At the Mac's size, drawn small enough to see its whole width.
        var size: CGFloat = 13
        if let g = live.grid, live.elsewhere { size = min(13, max(4, 13 * (bounds.width - 16) / (CGFloat(g.cols) * Self.cell(Self.font(13)).width))) }
        let font = Self.font(size), bold = Self.font(size, true), c = Self.cell(font)
        // With the keyboard up, the line being written stays in sight.
        let over = CGFloat(rows.count) * c.height + 8 - bounds.height
        let line = CGFloat((cursor?[1] ?? rows.count - 1) + 4) * c.height
        let shift = keyboard ? max(0, min(over, line - bounds.height)) : 0
        let color = { (v: Int) in UIColor(red: CGFloat(v >> 16 & 255) / 255, green: CGFloat(v >> 8 & 255) / 255, blue: CGFloat(v & 255) / 255, alpha: 1) }
        for (y, row) in rows.enumerated() {
            for r in row {
                guard r.count == 6, let x = r[0] as? Int, let w = r[1] as? Int, let t = r[2] as? String, let fg = r[3] as? Int, let bg = r[4] as? Int, let b = r[5] as? Bool else { continue }
                let at = CGRect(x: 8 + CGFloat(x) * c.width, y: 4 + CGFloat(y) * c.height - shift, width: CGFloat(w) * c.width, height: c.height)
                if bg >= 0 { color(bg).setFill(); UIRectFill(at) }
                (t as NSString).draw(at: at.origin, withAttributes: [.font: b ? bold : font, .foregroundColor: color(fg), .ligature: 0])
            }
        }
        if let cursor { UIColor(white: 1, alpha: 0.45).setFill(); UIRectFillUsingBlendMode(CGRect(x: 8 + CGFloat(cursor[0]) * c.width, y: 4 + CGFloat(cursor[1]) * c.height - shift, width: c.width, height: c.height), .normal) }
    }
}

struct Pane: UIViewRepresentable {
    let live: Live
    let typed: (String) -> Void
    let pairing: () -> Pairing?
    func makeUIView(context: Context) -> TerminalView {
        let v = TerminalView(live, pairing)
        v.typed = typed
        live.changed = { [weak v] in v?.setNeedsDisplay() }
        return v
    }
    func updateUIView(_ v: TerminalView, context: Context) { v.typed = typed }
}

struct TerminalScreen: View {
    let title: String
    @State private var live: Live
    @State private var text = ""
    @State private var ctrl = false
    @State private var attach = false
    @State private var failed: String?
    @Environment(Store.self) private var store
    @Environment(\.scenePhase) private var phase
    init(pane: String, title: String) { self.title = title; _live = State(initialValue: Live(pane)) }

    private var words: String {
        switch live.state {
        case .joining: "Opening…"
        case .live: live.elsewhere ? "In use on your Mac" : UIDevice.current.userInterfaceIdiom == .pad ? "Fitted to this iPad" : "Fitted to this phone"
        case .lost(let w): w
        case .ended: "Ended"
        }
    }
    var body: some View {
        VStack(spacing: 0) {
            if live.elsewhere {
                Button { live.bringBack() } label: { Label("In use on your Mac. Tap to bring it here.", systemImage: "macbook.and.iphone").font(.footnote).frame(maxWidth: .infinity, minHeight: 44).background(Ink.panel) }.foregroundStyle(Ink.text)
            }
            Pane(live: live, typed: { t in if !control(t) { live.key(t) } }) { store.pairing }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) {
            VStack(spacing: 8) {
                HStack(spacing: 5) {
                    key("esc", "\u{1b}"); key("tab", "\t")
                    Button { ctrl.toggle() } label: { cap("ctrl", on: ctrl) }.accessibilityAddTraits(ctrl ? .isSelected : [])
                    key("←", "\u{1b}[D", "Left"); key("↑", "\u{1b}[A", "Up"); key("↓", "\u{1b}[B", "Down"); key("→", "\u{1b}[C", "Right"); key("⏎", "\r", "Return")
                }
                Composer(text: $text, hint: ctrl ? "Letter to press with Ctrl" : "Message", busy: false, attach: { attach = true }) { live.say(text); text = "" }
            }
            .padding(.horizontal, 12).padding(.vertical, 8).background(Ink.side)
        }
        .background(Ink.bg)
        .navigationTitle(title).navigationSubtitle(words).navigationBarTitleDisplayMode(.inline)
        .toolbar { if case .lost = live.state { Button("Try again", systemImage: "arrow.clockwise") { live.connect(store.pairing) } } }
        .onChange(of: text) { _, t in
            // Ctrl, then a letter: sent as the key it makes.
            if control(t) { text = "" }
        }
        .onChange(of: phase) { _, p in if p == .background { live.leave() } else if p == .active { live.connect(store.pairing) } }
        .onChange(of: store.reach) { _, r in if r == .live, case .lost = live.state { live.connect(store.pairing) } }
        .onDisappear { live.leave() }
        .onAppear { live.connect(store.pairing) }
        .sheet(isPresented: $attach) {
            AttachSheet { f in
                Task {
                    do {
                        let r = try await store.ask("file", ["name": f.name, "data": f.data.base64EncodedString()])
                        if let p = r["path"] as? String { text += (text.isEmpty ? "" : " ") + p.replacingOccurrences(of: " ", with: "\\ ") + " " }
                    } catch { failed = error.localizedDescription }
                }
            }
        }
        .alert("Not sent", isPresented: .constant(failed != nil)) { Button("OK") { failed = nil } } message: { Text(failed ?? "") }
    }
    private func control(_ t: String) -> Bool {
        guard ctrl, let c = t.lowercased().unicodeScalars.last, (97...122).contains(c.value) else { return false }
        ctrl = false
        live.key(String(UnicodeScalar(c.value - 96)!))
        return true
    }
    private func cap(_ s: String, on: Bool = false) -> some View {
        Text(s).font(.system(size: 14, weight: .medium)).foregroundStyle(on ? Ink.bg : Ink.text).frame(maxWidth: .infinity, minHeight: 44).background(on ? Ink.link : Ink.panel, in: .rect(cornerRadius: 9))
    }
    private func key(_ s: String, _ bytes: String, _ name: String? = nil) -> some View {
        Button { live.key(bytes) } label: { cap(s) }.accessibilityLabel(name ?? s)
    }
}
