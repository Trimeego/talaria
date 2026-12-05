import SwiftUI

/// The same top of every list: its title, +, Settings, and the filter.
struct Page<C: View>: View {
    let title: String
    var filter = true
    @ViewBuilder let content: C
    @Environment(Store.self) private var store
    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 20) {
                if let t = store.trouble { Offline(why: t) }
                if filter, store.home.profiles.count > 1 { Chips() }
                if store.told { content } else if store.trouble == nil { ProgressView().frame(maxWidth: .infinity).padding(.top, 80) }
            }
            .padding(.horizontal, 16).padding(.bottom, 24)
        }
        .background(Ink.bg).navigationTitle(title)
        .toolbar {
            ToolbarItem { Button("New", systemImage: "plus") { store.sheet = .new(nil) }.disabled(!store.told) }
            ToolbarItem { Button("Settings", systemImage: "gearshape") { store.sheet = .settings } }
        }
        .refreshable { store.connect() }
    }
}

struct Offline: View {
    let why: String
    @Environment(Store.self) private var store
    var body: some View {
        HStack(alignment: .center, spacing: 12) {
            Image(systemName: "moon.zzz").foregroundStyle(Ink.muted).frame(width: 24)
            VStack(alignment: .leading, spacing: 2) {
                Text("Can't reach your Mac").font(.subheadline.weight(.semibold))
                Text(why + (store.lastSeen.map { " Last connected \(ago($0.timeIntervalSince1970).lowercased())." } ?? "")).font(.footnote).foregroundStyle(Ink.muted)
            }
            Spacer(minLength: 0)
            Button("Try again") { store.connect() }.font(.subheadline.weight(.medium)).foregroundStyle(Ink.link).frame(minHeight: 44)
        }
        .padding(.horizontal, 14).padding(.vertical, 8).background(Ink.panel, in: .rect(cornerRadius: 14))
    }
}

struct Chips: View {
    @Environment(Store.self) private var store
    var body: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                chip("All", nil)
                ForEach(store.home.profiles) { chip($0.label, $0.p) }
            }
        }
        .scrollIndicators(.hidden).scrollClipDisabled()
    }
    private func chip(_ t: String, _ p: String?) -> some View {
        let on = store.filter == p
        return Button { store.filter = p } label: {
            Text(t).font(.subheadline).foregroundStyle(on ? Ink.text : Ink.muted).padding(.horizontal, 14).frame(height: 34).background(on ? Ink.user : Ink.panel.opacity(0.5), in: .capsule).overlay(Capsule().stroke(on ? Ink.link : .clear)).frame(height: 44).contentShape(.rect)
        }
        .buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
    }
}

struct Group1<C: View>: View {
    let title: String
    var color = Ink.muted
    @ViewBuilder let content: C
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(title).font(.subheadline.weight(.semibold)).foregroundStyle(color).accessibilityAddTraits(.isHeader)
            VStack(spacing: 0) { content }.background(Ink.side, in: .rect(cornerRadius: 14)).overlay(RoundedRectangle(cornerRadius: 14).stroke(Ink.border))
        }
    }
}

func tone(_ state: String, _ new: Bool?) -> Color { state == "needs" ? Ink.accent : state == "failed" ? Ink.error : state == "working" ? Ink.working : new == true ? Ink.ok : Ink.muted }

/// A row's icon: its ESP Buddy character's face when it has one and the Mac sent it (a dot of the state's
/// colour at its corner), else the usual symbol. Only a fun extra: anything missing means the symbol.
struct Mark: View {
    let icon: String, color: Color
    var face: String? = nil, size: CGFloat = 24, quiet = false
    @Environment(Store.self) private var store
    var body: some View {
        Group {
            if let face, let img = store.faces[face] {
                Image(uiImage: img).resizable().scaledToFit().frame(width: size, height: size)
                    .clipShape(.rect(cornerRadius: 5))
                    .overlay(alignment: .bottomTrailing) {
                        if !quiet { Circle().fill(color).frame(width: 8, height: 8).overlay(Circle().stroke(Ink.bg, lineWidth: 1.5)).offset(x: 2, y: 2) }
                    }
            } else {
                Image(systemName: icon).foregroundStyle(color)
            }
        }
        .frame(width: size)
        .task(id: face) { if let face { await store.loadFace(face) } }
    }
}

struct Row1: View {
    let icon: String, title: String, about: String, at: String, color: Color
    var face: String? = nil, quiet = true
    var body: some View {
        HStack(spacing: 12) {
            Mark(icon: icon, color: color, face: face, quiet: quiet)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).fontWeight(.medium).lineLimit(1)
                if !about.isEmpty { Text(about).font(.footnote).foregroundStyle(color).lineLimit(1) }
            }
            Spacer(minLength: 8)
            Text(at).font(.footnote).foregroundStyle(Ink.muted).fixedSize()
        }
        .padding(.horizontal, 14).frame(minHeight: 60)
    }
}

/// A session or a terminal, in a list of both.
enum Work: Identifiable {
    case session(Item), terminal(Term)
    var id: String { switch self { case .session(let s): s.p + s.id; case .terminal(let t): t.id } }
    var state: String { switch self { case .session(let s): s.state; case .terminal(let t): t.state } }
    var new: Bool { switch self { case .session(let s): s.new == true; case .terminal(let t): t.new == true } }
    var place: Place { switch self { case .session(let s): .session(s.key); case .terminal(let t): .terminal(t.panes[0], t.title) } }
    var title: String { switch self { case .session(let s): s.title; case .terminal(let t): t.title } }
    var face: String? { switch self { case .session(let s): s.face; case .terminal(let t): t.face } }
    var color: Color { tone(state, new) }
    var words: String {
        let why = switch self { case .session(let s): s.why; case .terminal(let t): t.why }
        return switch state { case "needs": why ?? "Needs you"; case "failed": "Failed"; case "working": "Working"; default: new ? "New reply" : "" }
    }
}

extension Store {
    var work: [Work] { terminals.map(Work.terminal) + sessions.map(Work.session) }
    var needs: Int { work.filter { $0.state == "needs" || $0.state == "failed" }.count }
}

struct WorkRow: View {
    let w: Work
    var project = true
    @Environment(Store.self) private var store
    var body: some View {
        let (icon, at, project): (String, Double, String) = switch w {
        case .session(let s): ("bubble.left", s.at, store.name(s.p, s.project))
        case .terminal(let t): ("terminal", 0, store.name(t.p, t.project))
        }
        Open(place: w.place) { Row1(icon: icon, title: w.title, about: [w.words, self.project ? project : ""].filter { !$0.isEmpty }.joined(separator: " · "), at: ago(at), color: w.color, face: w.face, quiet: w.state == "idle" && !w.new) }
    }
}

struct Now: View {
    @Environment(Store.self) private var store
    var body: some View {
        let all = store.work
        let needs = all.filter { $0.state == "needs" || $0.state == "failed" }, done = all.filter { $0.state == "idle" && $0.new }, working = all.filter { $0.state == "working" }
        Page(title: "Now") {
            part("Needs you", needs, Ink.accent)
            part("Finished", done, Ink.ok)
            part("Working", working, Ink.working)
            if needs.isEmpty, done.isEmpty, working.isEmpty {
                VStack(spacing: 8) {
                    Text("Nothing needs you").font(.headline)
                    Text("Sessions and terminals that are working or have finished show here.").font(.subheadline).foregroundStyle(Ink.muted).multilineTextAlignment(.center)
                }
                .frame(maxWidth: .infinity).padding(.top, 60)
            }
        }
    }
    @ViewBuilder private func part(_ t: String, _ w: [Work], _ c: Color) -> some View {
        if !w.isEmpty { Group1(title: t, color: c) { ForEach(Array(w.enumerated()), id: \.element.id) { i, x in if i > 0 { Divider().overlay(Ink.border).padding(.leading, 50) }; WorkRow(w: x) } } }
    }
}

struct Projects: View {
    @Environment(Store.self) private var store
    var body: some View {
        Page(title: "Projects") {
            ForEach(store.projects) { p in
                let all = store.work.filter { belongs($0, p) }
                VStack(spacing: 0) {
                    Open(place: .project(p.key)) {
                        HStack(spacing: 12) {
                            Image(systemName: p.home == true ? "house" : "folder.fill").foregroundStyle(p.home == true ? Ink.muted : Ink.of(p.color)).frame(width: 24)
                            Text(p.name).font(.headline).lineLimit(1)
                            Spacer()
                            if all.count > 3 { Text("\(all.count)").font(.footnote).foregroundStyle(Ink.muted) }
                            Image(systemName: "chevron.right").font(.caption).foregroundStyle(Ink.muted)
                        }
                        .padding(.horizontal, 14).frame(minHeight: 52)
                    }
                    ForEach(all.prefix(3)) { w in Divider().overlay(Ink.border).padding(.leading, 50); WorkRow(w: w, project: false) }
                }
                .background(Ink.side, in: .rect(cornerRadius: 14)).overlay(RoundedRectangle(cornerRadius: 14).stroke(Ink.border))
            }
            if store.projects.isEmpty { Text("No projects yet.").foregroundStyle(Ink.muted).frame(maxWidth: .infinity).padding(.top, 60) }
        }
    }
}
func belongs(_ w: Work, _ p: Project) -> Bool {
    switch w {
    case .session(let s): s.p == p.p && s.project == p.id
    case .terminal(let t): t.p == p.p && t.project == p.id
    }
}

/// A project's live work as tiles, then what came before.
struct ProjectPage: View {
    let at: At
    @Environment(Store.self) private var store
    @State private var screens: [String: String] = [:]
    var body: some View {
        let p = store.home.projects.first { $0.key == at }
        let all = p.map { p in store.home.terminals.map(Work.terminal).filter { belongs($0, p) } + store.home.sessions.map(Work.session).filter { belongs($0, p) } } ?? []
        let terminals = all.filter { if case .terminal = $0 { true } else { false } }
        let sessions = all.filter { if case .session = $0 { true } else { false } }
        let tiles = terminals + Array(sessions.prefix(max(2, 6 - terminals.count))), rest = sessions.dropFirst(max(2, 6 - terminals.count))
        let arts = store.home.artifacts.filter { $0.p == at.p && $0.project == at.id }
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                if let t = store.trouble { Offline(why: t) }
                if all.isEmpty { Text("Nothing here yet.").foregroundStyle(Ink.muted).frame(maxWidth: .infinity).padding(.top, 60) }
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 140), spacing: 12)], spacing: 12) {
                    ForEach(tiles) { w in Open(place: w.place) { Tile(w: w, screen: screen(w)) } }
                }
                if !arts.isEmpty { Group1(title: "Artifacts") { ForEach(arts) { a in ArtRow(a: a) } } }
                if !rest.isEmpty { Group1(title: "Earlier") { ForEach(Array(rest)) { WorkRow(w: $0, project: false) } } }
            }
            .padding(16)
        }
        .background(Ink.bg).navigationTitle(p?.name ?? "Project").navigationBarTitleDisplayMode(.inline)
        .toolbar { Button("New", systemImage: "plus") { store.sheet = .new(p) } }
        .task {
            // What the terminals show, every few seconds while these tiles are.
            while !Task.isCancelled {
                let panes = store.home.terminals.filter { $0.p == at.p && $0.project == at.id }.map { $0.panes[0] }.prefix(12)
                if !panes.isEmpty, store.reach == .live, let r = try? await store.ask("peek", ["panes": Array(panes)]), let t = r["text"] as? [String: String] { screens = t }
                try? await Task.sleep(for: .seconds(3))
            }
        }
    }
    private func screen(_ w: Work) -> String? { if case .terminal(let t) = w { screens[t.panes[0]] ?? "" } else { nil } }
}

struct Tile: View {
    let w: Work
    /// A terminal's screen; a session shows its latest words.
    let screen: String?
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Group {
                if let screen {
                    Text(screen.components(separatedBy: "\n").map { String($0.prefix(60)) }.joined(separator: "\n").trimmingCharacters(in: .whitespacesAndNewlines))
                        .font(.system(size: 6, design: .monospaced)).fixedSize().frame(minWidth: 0, maxWidth: .infinity, minHeight: 0, maxHeight: .infinity, alignment: .bottomLeading)
                } else if case .session(let s) = w { Text(s.text ?? "").font(.caption).foregroundStyle(Ink.muted).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading) }
            }
            .padding(10).frame(height: 116).frame(minWidth: 0, maxWidth: .infinity).clipped().background(screen == nil ? Ink.side : Color(red: 7 / 255, green: 17 / 255, blue: 38 / 255)).foregroundStyle(screen == nil ? Ink.text : Color(white: 0.85))
            HStack(spacing: 8) {
                Mark(icon: screen == nil ? "bubble.left" : "terminal", color: w.color, face: w.face, size: 18, quiet: w.state == "idle" && !w.new).font(.footnote)
                VStack(alignment: .leading, spacing: 1) {
                    Text(w.title).font(.footnote.weight(.medium)).lineLimit(1)
                    if !w.words.isEmpty { Text(w.words).font(.caption2).foregroundStyle(w.color).lineLimit(1) }
                }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 10).frame(height: 48).background(Ink.panel)
        }
        .clipShape(.rect(cornerRadius: 14)).overlay(RoundedRectangle(cornerRadius: 14).stroke(w.state == "needs" ? Ink.accent : Ink.border))
    }
}

struct ArtRow: View {
    let a: Art
    @Environment(Store.self) private var store
    var body: some View {
        Open(place: .artifact(a)) { Row1(icon: a.pinned == true ? "pin.fill" : a.kind == "pdf" ? "doc" : "doc.richtext", title: a.title, about: store.name(a.p, a.project), at: ago(a.at), color: Ink.muted) }
    }
}
struct Artifacts: View {
    @Environment(Store.self) private var store
    var body: some View {
        Page(title: "Artifacts") {
            let pinned = store.artifacts.filter { $0.pinned == true }, rest = store.artifacts.filter { $0.pinned != true }
            if !pinned.isEmpty { Group1(title: "Pinned") { ForEach(pinned) { ArtRow(a: $0) } } }
            if !rest.isEmpty { Group1(title: "Recent") { ForEach(rest) { ArtRow(a: $0) } } }
            if store.artifacts.isEmpty { Text("Pages and reports your agents make show here.").foregroundStyle(Ink.muted).frame(maxWidth: .infinity).padding(.top, 60) }
        }
    }
}

struct Tasks: View {
    @Environment(Store.self) private var store
    @State private var lists: [String: [Task1]] = [:]
    @State private var failed: [String: String] = [:]
    @State private var problem: String?
    private var profiles: [Profile] { store.home.profiles.filter { $0.on == true && (store.filter == nil || store.filter == $0.p) } }
    var body: some View {
        Page(title: "Scheduled") {
            ForEach(profiles) { p in
                if let t = lists[p.p], !t.isEmpty { Group1(title: p.label) { ForEach(t) { row($0, p.p) } } }
                else if let f = failed[p.p] { Text("\(p.label): \(f)").font(.footnote).foregroundStyle(Ink.muted) }
            }
            if !profiles.isEmpty, profiles.allSatisfy({ lists[$0.p]?.isEmpty == true }) { Text("No scheduled tasks.").foregroundStyle(Ink.muted).frame(maxWidth: .infinity).padding(.top, 60) }
        }
        .task(id: profiles.map(\.p)) { while !Task.isCancelled { await load(); try? await Task.sleep(for: .seconds(20)) } }
        .alert("That did not work", isPresented: .constant(problem != nil)) { Button("OK") { problem = nil } } message: { Text(problem ?? "") }
    }
    private func load() async {
        for p in profiles where store.reach == .live {
            do {
                let r = try await store.ask("tasks", ["p": p.p])
                lists[p.p] = try JSONDecoder().decode([Task1].self, from: JSONSerialization.data(withJSONObject: r["tasks"] ?? []))
                failed[p.p] = nil
            } catch { failed[p.p] = error.localizedDescription }
        }
    }
    private func when(_ s: String?) -> String {
        guard let s else { return "" }
        let f = ISO8601DateFormatter(); f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        let d = f.date(from: s) ?? ISO8601DateFormatter().date(from: s)
        return d?.formatted(.relative(presentation: .named)) ?? ""
    }
    private func row(_ t: Task1, _ p: String) -> some View {
        HStack(spacing: 12) {
            Image(systemName: t.running ? "play.circle" : t.enabled ? "clock" : "pause.circle").foregroundStyle(t.running ? Ink.working : Ink.muted).frame(width: 24)
            VStack(alignment: .leading, spacing: 2) {
                Text(t.name).fontWeight(.medium).lineLimit(1)
                Text(t.schedule).font(.footnote).foregroundStyle(Ink.muted).lineLimit(1)
                Text(t.running ? "Running now" : t.error != nil ? "Last run failed" : !t.enabled ? "Paused" : t.last == nil ? "Has not run yet" : "Ran \(when(t.last))").font(.footnote).foregroundStyle(t.running ? Ink.working : t.error != nil ? Ink.error : Ink.muted).lineLimit(1)
            }
            Spacer(minLength: 8)
            Menu {
                Button("Run now", systemImage: "play") { act(t, p, "run") }.disabled(t.running)
                Button(t.enabled ? "Pause" : "Resume", systemImage: t.enabled ? "pause" : "clock") { act(t, p, t.enabled ? "pause" : "resume") }
            } label: { Image(systemName: "ellipsis").foregroundStyle(Ink.text).frame(width: 44, height: 44) }
            .accessibilityLabel("Actions for \(t.name)")
        }
        .padding(.leading, 14).padding(.trailing, 4).frame(minHeight: 76)
    }
    private func act(_ t: Task1, _ p: String, _ a: String) {
        Task {
            do { try await store.ask("task", ["p": p, "id": t.id, "action": a]); try? await Task.sleep(for: .seconds(1)); await load() } catch { problem = error.localizedDescription }
        }
    }
}
