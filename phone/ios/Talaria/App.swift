import SwiftUI

@main struct TalariaApp: App {
    @State private var store = Store()
    @State private var cover = Cover()
    @Environment(\.scenePhase) private var phase
    var body: some Scene {
        WindowGroup {
            Root().environment(store).tint(Ink.link).foregroundStyle(Ink.text)
                .task { store.start(); cover.set(store, phase != .active) }
                .onChange(of: store.locked) { cover.set(store, phase != .active) }
        }
        .onChange(of: phase) { _, p in store.phase(p); cover.set(store, p != .active) }
    }
}

/// Over everything, sheets included, while locked or out of sight (the app switcher keeps a picture).
@MainActor final class Cover {
    private var window: UIWindow?
    func set(_ store: Store, _ away: Bool) {
        guard store.locked || away else { window?.isHidden = true; window = nil; return }
        guard window == nil, let scene = UIApplication.shared.connectedScenes.compactMap({ $0 as? UIWindowScene }).first else { return }
        scene.windows.forEach { $0.endEditing(true) }
        let w = UIWindow(windowScene: scene)
        w.windowLevel = .alert + 1
        w.rootViewController = UIHostingController(rootView: Locked().environment(store))
        w.isHidden = false
        window = w
    }
}

struct Locked: View {
    @Environment(Store.self) private var store
    var body: some View {
        VStack(spacing: 20) {
            Image("Mark").resizable().scaledToFit().frame(width: 88, height: 88).clipShape(.rect(cornerRadius: 20)).accessibilityHidden(true)
            Text("Talaria").font(.title2.weight(.semibold)).foregroundStyle(Ink.text)
            if store.locked { Button("Unlock") { store.unlock() }.buttonStyle(Plain(wide: false)) }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity).background(Ink.bg)
    }
}

struct Root: View {
    @Environment(Store.self) private var store
    @Environment(\.horizontalSizeClass) private var width
    var body: some View {
        @Bindable var store = store
        Group {
            switch store.reach {
            case .signIn(let u): SignIn(url: u)
            case .unpaired: Pair()
            case .starting where !store.paired: Waiting()
            default: if store.wide { Wide() } else { Tabs() }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity).background(Ink.bg)
        .onChange(of: width, initial: true) { _, w in store.wide = w == .regular }
        .sheet(item: $store.sheet) { s in
            switch s {
            case .new(let p): NewWork(project: p)
            case .say(let p, let t): NewWork(project: p, text: t)
            case .settings: Settings()
            }
        }
    }
}

struct Waiting: View { var body: some View { VStack(spacing: 14) { ProgressView(); Text("Connecting…").foregroundStyle(Ink.muted) } } }

struct Tabs: View {
    @Environment(Store.self) private var store
    var body: some View {
        @Bindable var store = store
        TabView(selection: $store.tab) {
            Tab("Now", systemImage: "bolt", value: Store.Tab.now) { Stack(tab: .now) }.badge(store.needs)
            Tab("Projects", systemImage: "folder", value: Store.Tab.projects) { Stack(tab: .projects) }
            Tab("Artifacts", systemImage: "doc.richtext", value: Store.Tab.artifacts) { Stack(tab: .artifacts) }
            Tab("Scheduled", systemImage: "clock", value: Store.Tab.tasks) { Stack(tab: .tasks) }
        }
    }
}

/// One tab's screens. What is tapped grows to fill the screen, and shrinks back into its place.
struct Stack: View {
    let tab: Store.Tab
    @Environment(Store.self) private var store
    @Namespace private var zoom
    var body: some View {
        NavigationStack(path: Binding { store.path[tab] ?? [] } set: { store.path[tab] = $0 }) {
            Group {
                switch tab {
                case .now: Now()
                case .projects: Projects()
                case .artifacts: Artifacts()
                case .tasks: Tasks()
                }
            }
            .environment(\.zoom, zoom)
            .navigationDestination(for: Place.self) { p in
                Screen(place: p).environment(\.zoom, zoom).navigationTransition(.zoom(sourceID: p, in: zoom))
                    .toolbarVisibility(p.full ? .hidden : .automatic, for: .tabBar)
            }
        }
    }
}

struct Screen: View {
    let place: Place
    var body: some View {
        switch place {
        case .session(let at): SessionScreen(at: at)
        case .terminal(let pane, let t): TerminalScreen(pane: pane, title: t)
        case .project(let at): ProjectPage(at: at)
        case .artifact(let a): ArtifactScreen(art: a)
        }
    }
}
extension Place { var full: Bool { if case .project = self { false } else { true } } }

/// An iPad: the lists, a session, and a terminal or artifact, side by side.
struct Wide: View {
    @Environment(Store.self) private var store
    /// Held upright, an iPad has room for one of them.
    @State private var both = true
    var body: some View {
        @Bindable var store = store
        HStack(spacing: 0) {
            VStack(spacing: 0) {
                Stack(tab: store.tab).id(store.tab)
                HStack(spacing: 0) {
                    ForEach([(Store.Tab.now, "Now", "bolt"), (.projects, "Projects", "folder"), (.artifacts, "Artifacts", "doc.richtext"), (.tasks, "Scheduled", "clock")], id: \.1) { t in
                        Button { store.tab = t.0 } label: {
                            VStack(spacing: 4) { Image(systemName: t.2).frame(height: 22); Text(t.1).font(.caption2) }
                                .foregroundStyle(store.tab == t.0 ? Ink.text : Ink.muted).frame(maxWidth: .infinity, minHeight: 52)
                        }
                        .accessibilityAddTraits(store.tab == t.0 ? .isSelected : [])
                    }
                }
                .background(Ink.side)
            }
            .frame(width: 320)
            Divider().overlay(Ink.border).ignoresSafeArea()
            if let s = store.beside.session, both || !store.front || store.beside.other == nil { NavigationStack { SessionScreen(at: s) }.frame(maxWidth: .infinity) }
            if let o = store.beside.other, both || store.front || store.beside.session == nil {
                if store.beside.session != nil, both { Divider().overlay(Ink.border).ignoresSafeArea() }
                NavigationStack {
                    Screen(place: o).id(o).toolbar { ToolbarItem(placement: .cancellationAction) { Button("Close", systemImage: "xmark") { store.beside.other = nil } } }
                }
                .frame(maxWidth: .infinity)
            }
            if store.beside.session == nil, store.beside.other == nil { Text("Choose a session or terminal.").foregroundStyle(Ink.muted).frame(maxWidth: .infinity) }
        }
        .onGeometryChange(for: Bool.self) { $0.size.width > 1000 } action: { both = $0 }
    }
}

private struct ZoomKey: EnvironmentKey { static let defaultValue: Namespace.ID? = nil }
extension EnvironmentValues { var zoom: Namespace.ID? { get { self[ZoomKey.self] } set { self[ZoomKey.self] = newValue } } }

/// Opens a place, growing from here.
struct Open<L: View>: View {
    let place: Place
    @ViewBuilder let label: L
    @Environment(Store.self) private var store
    @Environment(\.zoom) private var zoom
    var body: some View {
        let b = Button { store.open(place) } label: { label.contentShape(.rect) }.buttonStyle(.plain)
        if let zoom { b.matchedTransitionSource(id: place, in: zoom) { $0.clipShape(.rect(cornerRadius: 14)) } } else { b }
    }
}
