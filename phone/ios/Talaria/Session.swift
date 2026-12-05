import SwiftUI

struct SessionScreen: View {
    let at: At
    @Environment(Store.self) private var store
    @State private var attach = false
    @State private var sending = false
    @State private var failed: String?
    private var s: Session? { store.session.flatMap { At(p: $0.p, id: $0.id) == at ? $0 : nil } }
    private var item: Item? { store.home.sessions.first { $0.key == at } }
    private var draft: Binding<String> { Binding { store.drafts[at] ?? "" } set: { store.drafts[at] = $0 } }
    private var words: String {
        if let t = store.trouble { return t }
        guard let s, s.ready else { return "Opening…" }
        switch s.state {
        case "needs": return "Needs you"
        case "failed": return "Last turn failed"
        case "working": return s.status ?? "Working"
        default: return s.model ?? "Ready"
        }
    }
    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 14) {
                if let s {
                    if s.earlier > 0 { Text("Earlier messages are on your Mac.").font(.footnote).foregroundStyle(Ink.muted).frame(maxWidth: .infinity) }
                    ForEach(s.order.compactMap { store.lines[$0] }) { RowView(line: $0) }
                    if let e = s.error, s.order.last.flatMap({ store.lines[$0]?.text }) != e { Label(e, systemImage: "exclamationmark.triangle").font(.footnote).foregroundStyle(Ink.error) }
                } else { ProgressView().frame(maxWidth: .infinity).padding(.top, 60) }
            }
            .padding(16).frame(maxWidth: 720).frame(maxWidth: .infinity)
        }
        .defaultScrollAnchor(.bottom).scrollDismissesKeyboard(.interactively)
        .background(Ink.bg)
        .safeAreaInset(edge: .bottom, spacing: 0) {
            VStack(spacing: 10) {
                // Above the message box, so a question is never scrolled out of sight.
                if let p = s?.prompts.first { PromptCard(prompt: p) { answer(p, $0) } }
                Composer(text: draft, hint: s?.running == true ? "Message, after this turn" : "Message", busy: sending, photos: s?.photos ?? 0, attach: { attach = true }, send: send)
            }
            .padding(.horizontal, 12).padding(.vertical, 8).frame(maxWidth: 744).frame(maxWidth: .infinity).background(Ink.side)
        }
        .navigationTitle(s?.title ?? item?.title ?? "Session").navigationSubtitle(words).navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if s?.running == true { ToolbarItem { Button("Stop", systemImage: "stop.fill") { act("stop", ["at": at.json]) } } }
            ToolbarItem {
                Menu("More", systemImage: "ellipsis") {
                    if let m = s?.model { Section("Model") { Text(m) } }
                    if let c = s?.cwd { Section("Folder") { Button(c, systemImage: "doc.on.doc") { UIPasteboard.general.string = c } } }
                }
            }
        }
        .onAppear { store.watch(at) }.onDisappear { store.unwatch(at) }
        .onChange(of: at) { _, a in store.watch(a) }
        .sheet(isPresented: $attach) {
            AttachSheet { f in
                Task {
                    do {
                        let r = try await store.ask("file", ["at": at.json, "name": f.name, "data": f.data.base64EncodedString()])
                        if let p = r["path"] as? String { store.drafts[at, default: ""] += (store.drafts[at]?.isEmpty == false ? "\n" : "") + p }
                    } catch { failed = error.localizedDescription }
                }
            }
        }
        .alert("That did not work", isPresented: .constant(failed != nil)) { Button("OK") { failed = nil } } message: { Text(failed ?? "") }
    }
    private func act(_ op: String, _ v: [String: Any]) { Task { do { try await store.ask(op, v) } catch { failed = error.localizedDescription } } }
    private func send() {
        let t = store.drafts[at] ?? ""
        store.drafts[at] = ""
        sending = true
        Task {
            // Refused: the words go back where they were.
            do {
                // An open question takes what is written as its answer.
                if let p = s?.prompts.first, p.kind != "approval" { try await store.ask("answer", ["at": at.json, "prompt": p.id, "gen": p.gen, "answer": t]) } else { try await store.ask("send", ["at": at.json, "text": t]) }
            } catch { failed = error.localizedDescription; if store.drafts[at]?.isEmpty != false { store.drafts[at] = t } }
            sending = false
        }
    }
    private func answer(_ p: Prompt, _ a: String) { act("answer", ["at": at.json, "prompt": p.id, "gen": p.gen, "answer": a]) }
}

/// An open question in full. Nothing is chosen for the user, and no answer stands out from the others.
struct PromptCard: View {
    let prompt: Prompt
    let answer: (String) -> Void
    @State private var said: String?
    @State private var tall: CGFloat = 60
    private func label(_ c: String) -> String {
        guard prompt.kind == "approval" else { return c }
        return ["once": "Allow once", "session": "Always for this session", "always": "Always allow", "deny": "Deny"][c] ?? c.prefix(1).uppercased() + c.dropFirst()
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Label(prompt.kind == "approval" ? "Wants to run a command" : "Has a question", systemImage: "hand.raised.fill").font(.subheadline.weight(.semibold)).foregroundStyle(Ink.accent)
            ScrollView { detail.onGeometryChange(for: CGFloat.self) { $0.size.height } action: { tall = $0 } }.frame(height: min(tall, 240)).scrollBounceBehavior(.basedOnSize)
            if said != nil || prompt.busy { HStack { ProgressView(); Text("Answering…").foregroundStyle(Ink.muted) }.frame(minHeight: 44) } else {
                VStack(spacing: 8) {
                    ForEach(prompt.choices, id: \.self) { c in
                        Button { said = c; answer(c); Task { try? await Task.sleep(for: .seconds(12)); said = nil } } label: { Text(label(c)).multilineTextAlignment(.center) }.buttonStyle(Plain())
                    }
                }
                if prompt.kind != "approval" { Text("Or write your answer below.").font(.footnote).foregroundStyle(Ink.muted) }
            }
        }
        .padding(14).frame(maxWidth: .infinity, alignment: .leading)
        .background(Ink.panel, in: .rect(cornerRadius: 14)).overlay(RoundedRectangle(cornerRadius: 14).stroke(Ink.accent.opacity(0.6)))
        .onChange(of: prompt.id) { said = nil }
    }
    private var detail: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let q = prompt.question { Text(q).textSelection(.enabled) }
            if let a = prompt.about { Text(a).font(.footnote).foregroundStyle(Ink.muted) }
            if let c = prompt.command { Text(c).font(.system(size: 13, design: .monospaced)).textSelection(.enabled).padding(10).frame(maxWidth: .infinity, alignment: .leading).background(Ink.code, in: .rect(cornerRadius: 8)) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct RowView: View {
    let line: Line
    @State private var open = false
    var body: some View {
        switch line.t {
        case "user":
            VStack(alignment: .trailing, spacing: 4) {
                Text(line.text ?? "").textSelection(.enabled).padding(.horizontal, 14).padding(.vertical, 10).background(Ink.user, in: .rect(cornerRadius: 16))
                if let s = line.sent { Text(s).font(.caption).foregroundStyle(s.hasPrefix("Not") ? Ink.error : Ink.muted) }
            }
            .frame(maxWidth: .infinity, alignment: .trailing).padding(.leading, 44)
        case "say": Words(text: line.text ?? "")
        case "error": Label(line.text ?? "", systemImage: "exclamationmark.triangle").foregroundStyle(Ink.error).textSelection(.enabled)
        case "note": Words(text: line.text ?? "").font(.footnote).foregroundStyle(Ink.muted)
        case "think": fold("Thinking", "brain", nil) { Text(line.text ?? "").font(.footnote).foregroundStyle(Ink.muted).textSelection(.enabled) }
        case "tool":
            fold(line.name ?? "Tool", line.failed == true ? "xmark.circle" : "wrench.and.screwdriver", line.about) {
                ForEach([line.args, line.diff, line.output].compactMap { $0 }.filter { !$0.isEmpty }, id: \.self) { CodeBlock(text: $0) }
            }
        default: EmptyView()
        }
    }
    private func fold(_ name: String, _ icon: String, _ about: String?, @ViewBuilder _ inside: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Button { withAnimation(.snappy) { open.toggle() } } label: {
                HStack(spacing: 8) {
                    if line.running == true { ProgressView().controlSize(.small).frame(width: 20) } else { Image(systemName: icon).foregroundStyle(line.failed == true ? Ink.error : Ink.muted).frame(width: 20) }
                    Text(name).fontWeight(.medium).foregroundStyle(Ink.text)
                    Text(about ?? "").foregroundStyle(Ink.muted).lineLimit(1).truncationMode(.middle)
                    Spacer(minLength: 4)
                    if let t = line.took { Text(t < 1 ? "<1s" : "\(Int(t))s").foregroundStyle(Ink.muted) }
                    Image(systemName: "chevron.right").font(.caption2).foregroundStyle(Ink.muted).rotationEffect(.degrees(open ? 90 : 0))
                }
                .font(.footnote).frame(minHeight: 44).contentShape(.rect)
            }
            .buttonStyle(.plain)
            if open { inside() }
        }
        .padding(.horizontal, 12).padding(.bottom, open ? 12 : 0).background(Ink.side, in: .rect(cornerRadius: 10)).overlay(RoundedRectangle(cornerRadius: 10).stroke(Ink.border))
    }
}
