import SwiftUI
import VisionKit
import SafariServices
import AVFoundation

/// Tailscale's own sign-in page, inside the app.
struct Safari: UIViewControllerRepresentable {
    let url: URL
    func makeUIViewController(context: Context) -> SFSafariViewController { SFSafariViewController(url: url) }
    func updateUIViewController(_ v: SFSafariViewController, context: Context) {}
}

struct Welcome<C: View>: View {
    let title: String, about: String
    @ViewBuilder let content: C
    var body: some View {
        VStack(spacing: 16) {
            Image("Mark").resizable().scaledToFit().frame(width: 72, height: 72).clipShape(.rect(cornerRadius: 16)).accessibilityHidden(true)
            Text(title).font(.title2.weight(.semibold)).multilineTextAlignment(.center)
            Text(about).foregroundStyle(Ink.muted).multilineTextAlignment(.center)
            content
        }
        .padding(24).frame(maxWidth: 460)
    }
}

struct SignIn: View {
    let url: URL
    @State private var open = false
    var body: some View {
        Welcome(title: "Connect to your Mac", about: "Tailscale keeps the connection private, between your own devices. Sign in with the account you used on your Mac.") {
            Button("Sign in to Tailscale") { open = true }.buttonStyle(Plain())
        }
        .sheet(isPresented: $open) { Safari(url: url).ignoresSafeArea() }
    }
}

struct Pair: View {
    @Environment(Store.self) private var store
    @State private var typed = ""
    @State private var wrong = false
    @State private var camera = AVCaptureDevice.authorizationStatus(for: .video) != .denied
    var body: some View {
        @Bindable var store = store
        Welcome(title: "Pair with your Mac", about: "On your Mac, open Talaria's Settings, choose Phone, and show a code.") {
            if DataScannerViewController.isSupported, camera {
                Scanner { wrong = !store.pair($0) }.frame(height: 300).clipShape(.rect(cornerRadius: 18)).accessibilityLabel("Camera, looking for the code")
            } else {
                if !camera { Text("The camera is off for Talaria. Turn it on in Settings, or paste the code's text.").font(.footnote).foregroundStyle(Ink.muted) }
                TextField("Paste the code's text", text: $typed).padding(.horizontal, 14).frame(height: 44).background(Ink.panel, in: .rect(cornerRadius: 10))
                Button("Pair") { wrong = !store.pair(typed) }.buttonStyle(Plain())
            }
            if wrong { Text("That is not a Talaria code.").foregroundStyle(Ink.error) }
        }
        .task { if await !AVCaptureDevice.requestAccess(for: .video) { camera = false } }
        .alert("Not paired", isPresented: .constant(store.refusal != nil)) { Button("OK") { store.refusal = nil } } message: { Text(store.refusal ?? "") }
    }
}

struct Scanner: UIViewControllerRepresentable {
    let found: (String) -> Void
    func makeCoordinator() -> C { C(found) }
    func makeUIViewController(context: Context) -> DataScannerViewController {
        let v = DataScannerViewController(recognizedDataTypes: [.barcode(symbologies: [.qr])], isHighlightingEnabled: true)
        v.delegate = context.coordinator
        try? v.startScanning()
        return v
    }
    func updateUIViewController(_ v: DataScannerViewController, context: Context) { try? v.startScanning() }
    final class C: NSObject, DataScannerViewControllerDelegate {
        let found: (String) -> Void
        init(_ f: @escaping (String) -> Void) { found = f }
        func dataScanner(_ s: DataScannerViewController, didAdd items: [RecognizedItem], allItems: [RecognizedItem]) {
            for case .barcode(let b) in items { if let t = b.payloadStringValue { found(t) } }
        }
    }
}

struct Settings: View {
    @Environment(Store.self) private var store
    @Environment(\.dismiss) private var dismiss
    @State private var tail = ""
    @State private var sure = false
    var body: some View {
        NavigationStack {
            Form {
                Section("Your Mac") {
                    LabeledContent("Connection", value: store.trouble == nil && store.reach == .live ? "Connected" : "Not connected")
                    LabeledContent("This phone is on", value: store.network)
                    if store.reach != .live, !tail.isEmpty { LabeledContent("Tailscale", value: tail) }
                    Button("Unpair this phone", role: .destructive) { sure = true }.foregroundStyle(Ink.error)
                }
                .listRowBackground(Ink.panel)
                Section {} footer: { Text("Talaria \(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""). Phones can also be removed on your Mac, in Settings → Phone.") }
            }
            .scrollContentBackground(.hidden).background(Ink.bg)
            .navigationTitle("Settings").navigationBarTitleDisplayMode(.inline)
            .task { let s = await Task.detached { Wire.status() }.value; tail = [s.state, s.why].filter { !$0.isEmpty }.joined(separator: ". ") }
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done", systemImage: "checkmark") { dismiss() } } }
            .confirmationDialog("Unpair this phone?", isPresented: $sure, titleVisibility: .visible) { Button("Unpair", role: .destructive) { dismiss(); store.unpair() } } message: { Text("To connect again, scan a new code on your Mac.") }
        }
        .presentationDetents([.medium])
    }
}

/// Starts a session, Claude Code or a terminal.
struct NewWork: View {
    @Environment(Store.self) private var store
    @Environment(\.dismiss) private var dismiss
    @State var project: Project?
    @State var text = ""
    private struct Model: Codable, Hashable { let provider: String, from: String, model: String; var `default`: Bool? }
    @State private var kind = 0
    @State private var branch = ""
    @State private var models: [Model] = []
    @State private var model: Model?
    @State private var busy = false
    @State private var failed: String?
    private var remote: Bool { project?.p.contains("@") == true }
    private var ready: Bool { !busy && (kind == 0 ? !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty : project?.path != nil && !remote) }
    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Kind", selection: $kind) { Text("Session").tag(0); Text("Claude Code").tag(1); Text("Terminal").tag(2) }.pickerStyle(.segmented).labelsHidden()
                }
                .listRowBackground(Color.clear).listRowInsets(EdgeInsets())
                Section {
                    Picker("Project", selection: $project) { ForEach(store.home.projects) { p in Text(p.name).tag(Optional(p)) } }
                    if project?.path != nil, !remote { LabeledContent("Branch") { TextField("Current", text: $branch).multilineTextAlignment(.trailing).autocorrectionDisabled().textInputAutocapitalization(.never) } }
                    if kind == 0, !models.isEmpty { Picker("Model", selection: $model) { ForEach(models, id: \.self) { m in Text(m.model).tag(Optional(m)) } } }
                }
                .listRowBackground(Ink.panel)
                if kind == 0 {
                    Section("What should it do?") { TextField("Describe the work", text: $text, axis: .vertical).lineLimit(4...10) }.listRowBackground(Ink.panel)
                } else if remote || project?.path == nil { Text("Choose a project with a folder on this Mac.").font(.footnote).foregroundStyle(Ink.muted).listRowBackground(Color.clear) }
            }
            .scrollContentBackground(.hidden).background(Ink.bg)
            .navigationTitle("New work").navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel", systemImage: "xmark") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { if busy { ProgressView() } else { Button("Start", action: start).disabled(!ready) } }
            }
        }
        .interactiveDismissDisabled(busy)
        .onAppear { if project == nil { project = store.projects.first } }
        .task(id: project?.p) {
            (models, model) = ([], nil)
            guard let p = project?.p, let r = try? await store.ask("models", ["p": p]), let d = try? JSONSerialization.data(withJSONObject: r["models"] ?? []) else { return }
            models = (try? JSONDecoder().decode([Model].self, from: d)) ?? []
            model = models.first { $0.default == true } ?? models.first
        }
        .alert("Not started", isPresented: .constant(failed != nil)) { Button("OK") { failed = nil } } message: { Text(failed ?? "") }
    }
    private func start() {
        guard let project else { return }
        busy = true
        Task {
            do {
                var v: [String: Any] = [:]
                let b = branch.trimmingCharacters(in: .whitespaces)
                if !b.isEmpty, !remote { v["branch"] = b }
                if let c = project.path, project.home != true || kind != 0 { v["cwd"] = c }
                if kind == 0 {
                    v["p"] = project.p; v["text"] = text
                    if let m = model, m.default != true { v["model"] = [m.provider, m.model] }
                    let r = try await store.ask("new", v)
                    guard let id = r["id"] as? String else { throw Trouble(words: "Your Mac did not say which session it started.") }
                    let at = At(p: project.p, id: id)
                    // The model asks to be confirmed on the Mac first: nothing was sent, and the words are kept.
                    if r["sent"] as? Bool == false { store.drafts[at] = text }
                    dismiss(); store.open(.session(at))
                } else {
                    v["claude"] = kind == 1
                    let r = try await store.ask("terminal", v)
                    guard let id = r["pane"] as? String else { throw Trouble(words: "The terminal did not open.") }
                    dismiss(); store.open(.terminal(id, kind == 1 ? "Claude Code" : "Terminal"))
                }
            } catch { failed = error.localizedDescription }
            busy = false
        }
    }
}
