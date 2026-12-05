import SwiftUI
import PhotosUI
import Speech
import AVFoundation

/// A message box: add a photo or file, type or dictate, send. Its buttons share one centre line.
struct Composer: View {
    @Binding var text: String
    var hint = "Message"
    var busy = false
    var photos = 0
    var attach: (() -> Void)?
    let send: () -> Void
    @State private var ear = Ear()
    private var empty: Bool { text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
    var body: some View {
        HStack(alignment: .bottom, spacing: 8) {
            if let attach {
                Button(action: attach) { Image(systemName: "plus").font(.body.weight(.medium)).frame(width: 44, height: 44).background(Ink.panel, in: .circle) }
                    .accessibilityLabel("Add a photo or file")
                    .overlay(alignment: .topTrailing) { if photos > 0 { Text("\(photos)").font(.caption2.bold()).foregroundStyle(Ink.bg).frame(minWidth: 18, minHeight: 18).background(Ink.link, in: .circle) } }
            }
            HStack(alignment: .bottom, spacing: 0) {
                TextField(hint, text: $text, axis: .vertical).lineLimit(1...6).padding(.leading, 16).padding(.vertical, 11).frame(minHeight: 44)
                Button { ear.toggle(text) { text = $0 } } label: { Image(systemName: ear.on ? "stop.circle.fill" : "mic").foregroundStyle(ear.on ? Ink.error : Ink.muted).frame(width: 44, height: 44) }
                    .accessibilityLabel(ear.on ? "Stop dictating" : "Dictate")
            }
            .background(Ink.panel, in: .rect(cornerRadius: 22))
            Button { ear.stop(); send() } label: { Image(systemName: "arrow.up").font(.body.weight(.semibold)).foregroundStyle(empty ? Ink.muted : Ink.bg).frame(width: 44, height: 44).background(empty ? Ink.panel : Ink.link, in: .circle) }
                .disabled(empty || busy).accessibilityLabel("Send")
        }
        .foregroundStyle(Ink.text)
        .onDisappear { ear.stop() }
        .alert("Dictation is off", isPresented: $ear.refused) { Button("OK") {} } message: { Text("Allow the microphone and speech recognition for Talaria in Settings.") }
    }
}

/// Dictation, on this phone when it can be.
@MainActor @Observable final class Ear {
    var on = false
    var refused = false
    @ObservationIgnored private let engine = AVAudioEngine()
    @ObservationIgnored private var task: SFSpeechRecognitionTask?
    @ObservationIgnored private var request: SFSpeechAudioBufferRecognitionRequest?

    func toggle(_ before: String, _ heard: @escaping (String) -> Void) {
        if on { return stop() }
        Task {
            let speech = await withCheckedContinuation { c in SFSpeechRecognizer.requestAuthorization { c.resume(returning: $0 == .authorized) } }
            guard speech, await AVAudioApplication.requestRecordPermission() else { refused = true; return }
            begin(before.isEmpty || before.hasSuffix(" ") ? before : before + " ", heard)
        }
    }
    private func begin(_ before: String, _ heard: @escaping (String) -> Void) {
        guard let r = SFSpeechRecognizer(), r.isAvailable else { return }
        let q = SFSpeechAudioBufferRecognitionRequest()
        q.requiresOnDeviceRecognition = r.supportsOnDeviceRecognition
        let s = AVAudioSession.sharedInstance()
        do {
            try s.setCategory(.record, mode: .measurement, options: .duckOthers)
            try s.setActive(true)
            let f = engine.inputNode.outputFormat(forBus: 0)
            guard f.sampleRate > 0 else { return }
            engine.inputNode.installTap(onBus: 0, bufferSize: 1024, format: f) { b, _ in q.append(b) }
            engine.prepare()
            try engine.start()
        } catch { return stop() }
        (request, on) = (q, true)
        task = r.recognitionTask(with: q) { [weak self] got, err in
            let (t, end) = (got?.bestTranscription.formattedString, err != nil || got?.isFinal == true)
            DispatchQueue.main.async { MainActor.assumeIsolated { if self?.request === q { if let t { heard(before + t) }; if end { self?.stop() } } } }
        }
    }
    func stop() {
        guard on else { return }
        on = false
        engine.stop()
        engine.inputNode.removeTap(onBus: 0)
        request?.endAudio()
        task?.cancel()
        (request, task) = (nil, nil)
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}

struct Picked { let name: String; let data: Data }

/// Camera and files, with recent photos below.
struct AttachSheet: View {
    let add: (Picked) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var photo: PhotosPickerItem?
    @State private var camera = false
    @State private var files = false
    @State private var problem: String?
    /// The most the Mac takes.
    private let most = 16 * 1024 * 1024
    var body: some View {
        NavigationStack {
            VStack(spacing: 12) {
                HStack(spacing: 10) {
                    if UIImagePickerController.isSourceTypeAvailable(.camera) { Button { camera = true } label: { Label("Camera", systemImage: "camera") }.buttonStyle(Plain()) }
                    Button { files = true } label: { Label("Files", systemImage: "folder") }.buttonStyle(Plain())
                }
                .padding(.horizontal, 16)
                PhotosPicker("Photos", selection: $photo, matching: .images).photosPickerStyle(.inline).photosPickerDisabledCapabilities(.selectionActions).photosPickerAccessoryVisibility(.hidden, edges: .all)
            }
            .navigationTitle("Add").navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel", systemImage: "xmark") { dismiss() } } }
            .background(Ink.bg)
        }
        .presentationDetents([.medium, .large])
        .onChange(of: photo) { _, p in
            guard let p else { return }
            Task { if let d = try? await p.loadTransferable(type: Data.self), let i = UIImage(data: d) { image(i) } else { problem = "That photo could not be read." } }
        }
        .fullScreenCover(isPresented: $camera) { Camera { if let i = $0 { image(i) } else { camera = false } }.ignoresSafeArea() }
        .fileImporter(isPresented: $files, allowedContentTypes: [.item]) { r in
            guard case .success(let u) = r, u.startAccessingSecurityScopedResource() else { return }
            defer { u.stopAccessingSecurityScopedResource() }
            let size = (try? u.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0
            guard size <= most, let d = try? Data(contentsOf: u) else { problem = "That file is larger than 16 MB."; return }
            done(Picked(name: u.lastPathComponent, data: d))
        }
        .alert("Not added", isPresented: .constant(problem != nil)) { Button("OK") { problem = nil } } message: { Text(problem ?? "") }
    }
    /// Sent as a JPEG an agent can read, without the place it was taken.
    private func image(_ i: UIImage) {
        let k = min(1, 2400 / max(i.size.width, i.size.height))
        let size = CGSize(width: i.size.width * k, height: i.size.height * k)
        let f = UIGraphicsImageRendererFormat(); f.scale = 1
        let d = UIGraphicsImageRenderer(size: size, format: f).jpegData(withCompressionQuality: 0.85) { _ in i.draw(in: CGRect(origin: .zero, size: size)) }
        done(Picked(name: "photo.jpg", data: d))
    }
    private func done(_ p: Picked) { add(p); dismiss() }
}

struct Camera: UIViewControllerRepresentable {
    let done: (UIImage?) -> Void
    func makeCoordinator() -> C { C(done) }
    func makeUIViewController(context: Context) -> UIImagePickerController { let v = UIImagePickerController(); v.sourceType = .camera; v.delegate = context.coordinator; return v }
    func updateUIViewController(_ v: UIImagePickerController, context: Context) {}
    final class C: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        let done: (UIImage?) -> Void
        init(_ d: @escaping (UIImage?) -> Void) { done = d }
        func imagePickerController(_ p: UIImagePickerController, didFinishPickingMediaWithInfo i: [UIImagePickerController.InfoKey: Any]) { done(i[.originalImage] as? UIImage) }
        func imagePickerControllerDidCancel(_ p: UIImagePickerController) { done(nil) }
    }
}
