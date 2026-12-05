import SwiftUI
import Observation
import LocalAuthentication

struct Trouble: LocalizedError { let words: String; var errorDescription: String? { words } }

/// Everything the app knows, and its one connection to the Mac. It asks and is told; the Mac decides.
@MainActor @Observable final class Store {
    enum Reach: Equatable { case starting, signIn(URL), unpaired, connecting, live, away(String) }
    enum Tab: Hashable { case now, projects, artifacts, tasks }

    var reach: Reach = .starting
    var home = Home()
    /// The lists have arrived at least once since the app opened.
    var told = false
    var lastSeen: Date?
    var session: Session?
    var lines: [UInt64: Line] = [:]
    var drafts: [At: String] = [:]
    var filter: String?
    var tab = Tab.now
    var path: [Tab: [Place]] = [:]
    var locked = Store.canLock
    /// Without a passcode on the phone there is nothing to lock with.
    private static var canLock: Bool {
        #if DEBUG
        if ProcessInfo.processInfo.environment["TALARIA_UNLOCKED"] != nil { return false }
        #endif
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: nil)
    }

    /// Why the Mac cannot be reached, until it can be.
    var trouble: String?
    var sheet: Sheet?
    /// Room for lists, a session and a terminal side by side (an iPad).
    var wide = false
    var beside: (session: At?, other: Place?) = (nil, nil)
    /// Where only one fits beside the lists: the terminal or artifact, not the session.
    var front = false
    @ObservationIgnored private(set) var pairing = Pairing.load()
    @ObservationIgnored private var code: Code?
    @ObservationIgnored private var watching: At?
    @ObservationIgnored private var fd: Int32 = -1
    @ObservationIgnored private var run = 0
    @ObservationIgnored private var joined = false
    @ObservationIgnored private var awaySince: Date?
    @ObservationIgnored private var opened = false
    /// Requests not answered yet, sent again on the next connection: the Mac acts on each once.
    @ObservationIgnored private var waiting: [String: (line: Data, done: CheckedContinuation<[String: Any], Error>)] = [:]
    @ObservationIgnored private let out = DispatchQueue(label: "talaria.out")

    var paired: Bool { pairing != nil || code != nil }

    // MARK: getting in

    func start() {
        if locked { unlock() }
        #if DEBUG
        let env = ProcessInfo.processInfo.environment
        let control = env["TALARIA_CONTROL"]
        if let c = env["TALARIA_CODE"], !c.isEmpty { pairing = nil; code = try? JSONDecoder().decode(Code.self, from: Data(c.utf8)) }
        #else
        let control: String? = nil
        #endif
        Wire.watchNetwork { n in self.later { s in
            let moved = s.network != "" && s.network != n
            s.network = n
            if moved, s.awaySince == nil, case .away = s.reach { s.connect() }
        } }
        Task.detached {
            guard Wire.start(control: control) else { return await self.set(.away("Tailscale could not start on this phone.")) }
            while true {
                let s = Wire.status()
                if s.state == "Running" { break }
                if let u = s.url { await self.set(.signIn(u)) }
                try? await Task.sleep(for: .milliseconds(300))
            }
            await self.join()
        }
    }
    private func set(_ r: Reach) { if reach != r { reach = r } }
    private func join() {
        joined = true
        if paired { connect() } else { reach = .unpaired }
    }
    func pair(_ text: String) -> Bool {
        guard let c = try? JSONDecoder().decode(Code.self, from: Data(text.trimmingCharacters(in: .whitespacesAndNewlines).utf8)) else { return false }
        drop()
        (code, pairing) = (c, nil)
        connect()
        return true
    }
    func unpair() {
        Pairing.keep(nil)
        drop()
        (code, pairing, home, session, told, opened) = (nil, nil, Home(), nil, false, false)
        (lines, drafts, path, beside, trouble, watching, filter) = ([:], [:], [:], (nil, nil), nil, nil, nil)
        waiting.values.forEach { $0.done.resume(throwing: Trouble(words: "This phone is no longer paired.")) }
        waiting = [:]
        reach = .unpaired
    }

    // MARK: the connection

    func connect() {
        guard joined, paired, reach != .live, reach != .connecting else { return }
        reach = .connecting
        run += 1
        let mine = run
        var hello: [String: Any] = ["v": 1]
        let address: String
        if let p = pairing { hello["token"] = p.token; address = p.address } else {
            hello["pair"] = code!.s; hello["name"] = UIDevice.current.name; address = code!.a
        }
        let line = Wire.json(hello)
        DispatchQueue.global(qos: .userInitiated).async {
            guard let fd = Wire.dial(address) else { return self.later { $0.lost(mine, "It may be asleep or offline.") } }
            let r = Wire.Reader(fd)
            guard Wire.write(fd, line), let l = r.line(), let v = (try? JSONSerialization.jsonObject(with: l)) as? [String: Any] else {
                close(fd)
                return self.later { $0.lost(mine, "Talaria is not answering there.") }
            }
            guard v["ok"] as? Bool == true else {
                close(fd)
                let why = v["error"] as? String ?? "Your Mac refused the connection.", removed = v["unpaired"] as? Bool == true
                return self.later { $0.refused(mine, why, removed) }
            }
            let token = v["token"] as? String
            self.later { $0.began(mine, fd, address, token) }
            while let l = r.line() { self.later { $0.heard(mine, l) } }
            close(fd)
            self.later { $0.lost(mine, "The connection was lost.") }
        }
    }
    private nonisolated func later(_ f: @escaping @MainActor (Store) -> Void) {
        DispatchQueue.main.async { MainActor.assumeIsolated { f(self) } }
    }
    private func began(_ r: Int, _ c: Int32, _ address: String, _ token: String?) {
        guard r == run else { shutdown(c, SHUT_RDWR); return }
        fd = c
        if let token {
            pairing = Pairing(address: address, token: token)
            code = nil
            Pairing.keep(pairing)
        }
        reach = .live
        trouble = nil
        if let watching { write(["op": "watch", "at": watching.json]) }
        for w in waiting.values { send(w.line) }
    }
    private func lost(_ r: Int, _ why: String) {
        guard r == run else { return }
        fd = -1
        reach = .away(why)
        trouble = why
        // Try again by itself while the app is open.
        Task { try? await Task.sleep(for: .seconds(4)); if r == run, awaySince == nil, case .away = reach { connect() } }
    }
    private func refused(_ r: Int, _ why: String, _ removed: Bool) {
        guard r == run else { return }
        fd = -1
        if removed { unpair(); refusal = "This phone was removed on your Mac. To connect again, scan a new code there."; return }
        if code != nil { code = nil; reach = .unpaired; refusal = why } else { reach = .away(why); trouble = why }
    }
    var refusal: String?
    /// What the phone is on: Wi-Fi, Cellular.
    var network = ""
    private func drop() {
        run += 1
        if fd >= 0 { shutdown(fd, SHUT_RDWR) }
        fd = -1
        if reach == .live || reach == .connecting { reach = .away("") }
    }
    private func send(_ d: Data) {
        guard fd >= 0 else { return }
        let c = fd
        out.async { _ = Wire.write(c, d) }
    }
    private func write(_ v: [String: Any]) { send(Wire.json(v)) }

    private struct Push: Decodable { var push: String?; var home: Home?; var session: Session?; var re: String? }
    private func heard(_ r: Int, _ l: Data) {
        guard r == run else { return }
        lastSeen = Date()
        guard let m = try? JSONDecoder().decode(Push.self, from: l) else { return }
        if let re = m.re {
            let v = (try? JSONSerialization.jsonObject(with: l)) as? [String: Any] ?? [:]
            if let w = waiting.removeValue(forKey: re) {
                if v["ok"] as? Bool == true { w.done.resume(returning: v) } else { w.done.resume(throwing: Trouble(words: v["error"] as? String ?? "Your Mac could not do that.")) }
            }
        }
        if let h = m.home { home = h; told = true; openFirst() }
        if let s = m.session, At(p: s.p, id: s.id) == watching {
            for x in s.rows { lines[x.k] = x }
            let keep = Set(s.order)
            lines = lines.filter { keep.contains($0.key) }
            session = s
        }
    }

    /// ESP Buddy faces the Mac sent, by name; a name it would not give is not asked for again this run.
    var faces: [String: UIImage] = [:]
    @ObservationIgnored private var facesAsked: Set<String> = []

    /// Fetches a face once. Any failure (an older Mac, a bad picture) only leaves the usual icon.
    func loadFace(_ name: String) async {
        guard faces[name] == nil, !facesAsked.contains(name), reach == .live, faces.count < 64 else { return }
        facesAsked.insert(name)
        guard let r = try? await ask("face", ["name": name]), let b = r["png"] as? String, b.count < 400_000,
              let d = Data(base64Encoded: b), let img = UIImage(data: d),
              img.size.width > 0, img.size.width <= 512, img.size.height <= 512 else { return }
        faces[name] = img
    }

    /// Asks the Mac for something and waits for its answer, over a new connection if this one drops.
    @discardableResult func ask(_ op: String, _ v: [String: Any] = [:]) async throws -> [String: Any] {
        let n = UUID().uuidString
        let line = Wire.json(v.merging(["op": op, "n": n]) { a, _ in a })
        Task { try? await Task.sleep(for: .seconds(op == "file" || op == "artifact" ? 300 : 75)); waiting.removeValue(forKey: n)?.done.resume(throwing: Trouble(words: "Your Mac did not answer. Check before trying again.")) }
        return try await withCheckedThrowingContinuation { c in
            waiting[n] = (line, c)
            send(line)
        }
    }
    func watch(_ at: At?) {
        guard at != watching else { return }
        (watching, session, lines) = (at, nil, [:])
        write(["op": "watch", "at": at.map { $0.json as Any } ?? NSNull()])
    }
    func unwatch(_ at: At) { if watching == at { watch(nil) } }

    // MARK: coming and going

    func phase(_ p: ScenePhase) {
        switch p {
        case .background:
            awaySince = Date()
            drop()
        case .active:
            if awaySince == nil { return connect() }
            if let a = awaySince, Date().timeIntervalSince(a) > 180, Store.canLock { locked = true }
            if let a = awaySince, Date().timeIntervalSince(a) > 3600 { opened = false }
            awaySince = nil
            connect()
            if locked { unlock() }
        default: break
        }
    }
    func unlock() {
        LAContext().evaluatePolicy(.deviceOwnerAuthentication, localizedReason: "Unlock your sessions and terminals.") { ok, _ in
            if ok { self.later { $0.locked = false } }
        }
    }

    // MARK: lists

    private func mine(_ p: String) -> Bool { filter == nil || filter == p }
    var sessions: [Item] { home.sessions.filter { mine($0.p) } }
    var projects: [Project] { home.projects.filter { mine($0.p) } }
    var terminals: [Term] { home.terminals.filter { mine($0.p) } }
    var artifacts: [Art] { home.artifacts.filter { mine($0.p) } }
    func name(_ p: String, _ project: String?) -> String { home.projects.first { $0.p == p && $0.id == project }?.name ?? "" }

    private func openFirst() {
        guard !opened else { return }
        opened = true
        #if DEBUG
        if show() { return }
        #endif
        guard (path[tab] ?? []).isEmpty else { return }
        switch Opening.choose(home, now: Date().timeIntervalSince1970) {
        case .now: tab = .now
        case .session(let at): tab = .projects; open(.session(at))
        case .projects: tab = .projects
        }
    }
    func open(_ p: Place) {
        switch p {
        case .session(let at) where wide: beside.session = at; front = false
        case .terminal where wide, .artifact where wide: beside.other = p; front = true
        default: path[tab, default: []].append(p)
        }
    }
    #if DEBUG
    /// Opens a screen by name, for pictures of it in a simulator (which cannot be tapped from a script).
    private func show() -> Bool {
        guard let name = ProcessInfo.processInfo.environment["TALARIA_SHOW"] else { return false }
        switch name {
        case "projects": tab = .projects
        case "artifacts": tab = .artifacts
        case "tasks": tab = .tasks
        case "project": tab = .projects; if let p = home.projects.first(where: { p in home.terminals.contains { $0.project == p.id } }) ?? home.projects.first(where: { $0.home != true }) { open(.project(p.key)) }
        case "session": if let s = home.sessions.first(where: { $0.state == "needs" }) ?? home.sessions.first { open(.session(s.key)) }
        case "read": if let s = home.sessions.first(where: { $0.state != "needs" }) { open(.session(s.key)) }
        case "terminal": if let t = home.terminals.first { open(.terminal(t.panes[0], t.title)) }
        case "type":
            // A terminal tapped and typed in, as a finger would.
            if let t = home.terminals.first { open(.terminal(t.panes[0], t.title)) }
            Task {
                try? await Task.sleep(for: .seconds(4))
                func find(_ v: UIView) -> TerminalView? { v as? TerminalView ?? v.subviews.lazy.compactMap(find).first }
                guard let v = UIApplication.shared.connectedScenes.compactMap({ ($0 as? UIWindowScene)?.keyWindow }).lazy.compactMap(find).first else { return }
                for _ in 0..<3 { v.tapped(); try? await Task.sleep(for: .milliseconds(700)) }
                for c in "echo typed herex" { v.insertText(String(c)) }
                v.deleteBackward(); v.insertText("\n")
            }
        case "artifact": if let a = home.artifacts.first { open(.artifact(a)) }
        case "both": if let s = home.sessions.first { open(.session(s.key)) }; if let t = home.terminals.first { open(.terminal(t.panes[0], t.title)) }
        case "new": sheet = .new(nil)
        case "settings": sheet = .settings
        default: break
        }
        return true
    }
    #endif
}

enum Sheet: Identifiable {
    case new(Project?), settings
    /// The same form with its message begun, as "Ask for a change" does.
    case say(Project?, String)
    var id: String { switch self { case .new: "new"; case .settings: "settings"; case .say: "say" } }
}

enum Place: Hashable { case session(At), terminal(String, String), project(At), artifact(Art) }
