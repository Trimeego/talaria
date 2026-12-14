// talaria-voice (ADR 0023): the Mac's microphone and speaker for Talaria. One JSON object a line each way on
// stdin and stdout; it ends when Talaria closes stdin. Never print words anywhere else.
import AVFoundation
import Speech

setvbuf(stdout, nil, _IOLBF, 0)
let out = NSLock()
@Sendable func tell(_ o: [String: Any]) {
    guard let d = try? JSONSerialization.data(withJSONObject: o, options: .sortedKeys) else { return }
    out.withLock { FileHandle.standardOutput.write(d + [10]) }
}

@MainActor func take(_ o: [String: Any], _ edge: Edge) {
    let id = o["id"] as? Int ?? -1
    switch o["do"] as? String {
    case "voices": tell(["voices": Voices.list()])
    case "voice": edge.voice = (o["voice"] as? String).flatMap(Voices.named)
    case "rest": edge.rest()
    case "listen": edge.listen()
    case "release": edge.release()
    case "say": edge.say(id, o["text"] as? String ?? "", secret: o["private"] as? Bool ?? false)
    case "sample": edge.say(-1, o["text"] as? String ?? "", voice: (o["voice"] as? String).flatMap(Voices.named))
    case "duck": edge.duck(id)
    case "resume": edge.resume(id)
    case "hush": edge.hush(id)
    case "model": Task { await model() }
    default: break
    }
}

/// Apple's speech model for the person's language: on this Mac already, or fetched now.
func model() async {
    guard SpeechTranscriber.isAvailable, let l = await SpeechTranscriber.supportedLocale(equivalentTo: Locale.current) else { return tell(["model": "unsupported"]) }
    let t = SpeechTranscriber(locale: l, transcriptionOptions: [], reportingOptions: [], attributeOptions: [.transcriptionConfidence])
    do {
        if await AssetInventory.status(forModules: [t]) != .installed {
            tell(["model": "fetching"])
            try await AssetInventory.assetInstallationRequest(supporting: [t])?.downloadAndInstall()
        }
        tell(["model": "ready"])
    } catch { tell(["model": "failed"]) }
}

let edge = MainActor.assumeIsolated { Edge(tell: tell) }
if CommandLine.arguments.contains("--muted") { MainActor.assumeIsolated { edge.muted = true } }
// Installed or removed voices show up without a restart.
NotificationCenter.default.addObserver(forName: AVSpeechSynthesizer.availableVoicesDidChangeNotification, object: nil, queue: .main) { _ in
    tell(["voices": Voices.list()])
}
Thread.detachNewThread {
    while let l = readLine() {
        guard let o = try? JSONSerialization.jsonObject(with: Data(l.utf8)) as? [String: Any] else { continue }
        nonisolated(unsafe) let o2 = o
        DispatchQueue.main.async { MainActor.assumeIsolated { take(o2, edge) } }
    }
    exit(0)
}
RunLoop.main.run()
