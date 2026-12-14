// Phase 0 of ADR 0023, the part that needs a person: echo, interrupting and push-to-talk, with voice
// processing on. Shows counts and timings; what was said is neither kept nor shown.
import AVFoundation
import Speech
import SwiftUI

/// This device's English voices, best first (premium, enhanced, then the basic ones every device has).
func bestVoices() -> [AVSpeechSynthesisVoice] {
    let basic = AVSpeechSynthesisVoice(language: "en-US")?.identifier
    return AVSpeechSynthesisVoice.speechVoices()
        .filter { $0.language.hasPrefix("en") && !$0.voiceTraits.contains(.isNoveltyVoice) }
        .sorted { a, b in
            if a.quality != b.quality { return a.quality.rawValue > b.quality.rawValue }
            if (a.identifier == basic) != (b.identifier == basic) { return a.identifier == basic }
            return a.name < b.name
        }
}
func tier(_ v: AVSpeechSynthesisVoice) -> String {
    switch v.quality { case .premium: "premium"; case .enhanced: "enhanced"; default: "basic" }
}

/// One engine for both directions, so the canceller hears what is played.
@MainActor final class Edge {
    let engine = AVAudioEngine(), player = AVAudioPlayerNode(), synth = AVSpeechSynthesizer()
    var processed = "off"
    var voice = bestVoices().first
    private var feed: AsyncStream<AnalyzerInput>.Continuation?
    private var analyzer: SpeechAnalyzer?
    private var reader: Task<(String, Double), Error>?
    private let meter = Meter()

    /// The loudest moment since a point in time, from the audio thread.
    final class Meter: @unchecked Sendable {
        private let lock = NSLock(); private var first: ContinuousClock.Instant?; private var opened: ContinuousClock.Instant?; private var secs = 0.0; private var peak: Float = -120; private var gate: Float = -40
        func reset(gate g: Float = -40) { lock.withLock { first = nil; peak = -120; gate = g; opened = nil; secs = 0 } }
        /// Audio that reached us: when the first of it came, and how much.
        func got(_ s: Double) { lock.withLock { if opened == nil { opened = .now }; secs += s } }
        var sound: (first: ContinuousClock.Instant?, seconds: Double) { lock.withLock { (opened, secs) } }
        func add(_ db: Float) { lock.withLock { peak = max(peak, db); if db > gate, first == nil { first = .now } } }
        var loudest: Float { lock.withLock { peak } }
        var onset: ContinuousClock.Instant? { lock.withLock { first } }
    }

    func start() async throws {
        guard await AVAudioApplication.requestRecordPermission() else { throw Trouble.refused }
        #if os(iOS)
        let s = AVAudioSession.sharedInstance()
        try s.setCategory(.playAndRecord, mode: .voiceChat, options: [.defaultToSpeaker, .allowBluetoothHFP])
        try s.setActive(true)
        #endif
        do { try engine.inputNode.setVoiceProcessingEnabled(true); processed = "on" }
        catch { processed = "refused (\((error as NSError).code))" }
        engine.attach(player)
    }
    enum Trouble: Error { case refused, noModel, noFormat }

    /// Starts the engine if it is not running. With voice processing the output must run at the device's own rate:
    /// left alone the mixer asks for 44.1 kHz, and a Bluetooth headset (24 kHz both ways) refuses to start (-10875).
    func wake() throws {
        guard !engine.isRunning else { return }
        var last: Error = Trouble.noFormat
        var tried: [Double] = []
        for r in [engine.inputNode.outputFormat(forBus: 0).sampleRate, 48000, 24000, 16000, 44100] where r > 0 && !tried.contains(r) {
            tried.append(r)
            engine.connect(engine.mainMixerNode, to: engine.outputNode, format: AVAudioFormat(standardFormatWithSampleRate: r, channels: 1))
            do { engine.prepare(); try engine.start(); rate = r; return } catch { last = error }
        }
        throw last
    }
    var rate = 0.0
    /// Wakes the engine and, the first time, waits: a Bluetooth headset drops what is played while it turns its
    /// microphone on, and says nothing when it is through. The wait is a guess that a person has to confirm.
    func ready() async throws {
        guard !engine.isRunning else { return }
        try wake()
        try await Task.sleep(for: .milliseconds(1500))
    }
    /// Starts listening. Its results go to `hear`.
    func listen() async throws {
        guard let l = await SpeechTranscriber.supportedLocale(equivalentTo: Locale(identifier: "en-US")) else { throw Trouble.noModel }
        let t = SpeechTranscriber(locale: l, transcriptionOptions: [], reportingOptions: [.volatileResults, .fastResults], attributeOptions: [])
        if await AssetInventory.status(forModules: [t]) != .installed {
            try await AssetInventory.assetInstallationRequest(supporting: [t])?.downloadAndInstall()
        }
        guard let to = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [t]) else { throw Trouble.noFormat }
        let (input, feed) = AsyncStream<AnalyzerInput>.makeStream(); self.feed = feed
        let a = SpeechAnalyzer(modules: [t]); analyzer = a
        try await a.prepareToAnalyze(in: to)
        try await a.start(inputSequence: input)
        let start = ContinuousClock.now
        reader = Task {
            var text = "", first = -1.0
            for try await r in t.results {
                if first < 0 { first = (ContinuousClock.now - start).ms }
                if r.isFinal { text += String(r.text.characters) }
            }
            return (text, first)
        }
        let node = engine.inputNode, from = node.outputFormat(forBus: 0)
        // Voice processing may hand over many channels; the first is the processed one.
        guard let mono = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: from.sampleRate, channels: 1, interleaved: false),
              let conv = AVAudioConverter(from: mono, to: to) else { throw Trouble.noFormat }
        meter.reset()
        let meter = meter
        node.removeTap(onBus: 0)
        node.installTap(onBus: 0, bufferSize: 1024, format: from) { b, _ in
            guard let src = b.floatChannelData?[0], let m = AVAudioPCMBuffer(pcmFormat: mono, frameCapacity: b.frameLength), b.frameLength > 0 else { return }
            m.frameLength = b.frameLength
            meter.got(Double(b.frameLength) / from.sampleRate)
            var sum: Float = 0
            for i in 0..<Int(b.frameLength) { m.floatChannelData![0][i] = src[i]; sum += src[i] * src[i] }
            meter.add(10 * log10(max(sum / Float(b.frameLength), 1e-12)))
            if let o = convert(m, conv) { feed.yield(AnalyzerInput(buffer: o)) }
        }
        try await ready()
    }
    /// Stops listening: the words heard, the first partial's time and how long the final text took.
    func stop() async throws -> (heard: [String], first: Double, final: Double) {
        engine.inputNode.removeTap(onBus: 0)
        feed?.finish()
        let end = ContinuousClock.now
        try await analyzer?.finalizeAndFinishThroughEndOfInput()
        guard let reader else { return ([], -1, -1) }
        let r = try await reader.value
        return (words(r.0), r.1, (ContinuousClock.now - end).ms)
    }
    /// Plays the line; returns once it starts, with how long that took.
    func say(_ text: String) async throws -> (wait: Double, seconds: Double) {
        let ask = ContinuousClock.now
        let s = await synthesise(synth, text, voice)
        guard let f = s.buffers.first?.format else { throw Trouble.noFormat }
        player.stop()
        engine.connect(player, to: engine.mainMixerNode, format: f)
        for b in s.buffers { player.scheduleBuffer(b, completionHandler: nil) }
        try await ready()
        player.play()
        return ((ContinuousClock.now - ask).ms, s.audio)
    }
    /// Two soft rising notes: it is listening now, for someone who is not looking at the screen.
    func chime() {
        guard let f = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1),
              let b = AVAudioPCMBuffer(pcmFormat: f, frameCapacity: 4800), let d = b.floatChannelData?[0] else { return }
        b.frameLength = 4800
        for i in 0..<4800 {
            let n = i % 2400, t = Float(n) / 24000, hz: Float = i < 2400 ? 660 : 880
            d[i] = 0.2 * sin(2 * .pi * hz * t) * sin(.pi * Float(n) / 2400)
        }
        player.stop()
        engine.connect(player, to: engine.mainMixerNode, format: f)
        player.scheduleBuffer(b, completionHandler: nil)
        player.play()
    }
    var level: Float { meter.loudest }
    var sound: (first: ContinuousClock.Instant?, seconds: Double) { meter.sound }
    var input: String { let f = engine.inputNode.outputFormat(forBus: 0); return "\(Int(f.sampleRate)) Hz, \(f.channelCount) channels" }
    func watch(gate: Float) { meter.reset(gate: gate) }
    var onset: ContinuousClock.Instant? { meter.onset }
}

@MainActor @Observable final class Bench {
    var lines: [String] = []
    var busy = false
    var holding = false
    var open = false
    var prompt = "Four short tests. Nothing you say is kept."
    @ObservationIgnored var keep: ((String) -> Void)?
    @ObservationIgnored let edge = Edge()
    @ObservationIgnored var ready = false
    @ObservationIgnored var quiet: Float = -50

    func say(_ s: String) { lines.append(s); keep?(s) }
    private func run(_ name: String, _ f: @escaping () async throws -> Void) {
        guard !busy else { return }
        busy = true
        Task {
            do {
                if !ready { try await edge.start(); ready = true; say("voice processing: \(edge.processed)") }
                try await f()
            } catch { say("\(name) failed: \(error is Edge.Trouble ? "\(error)" : "\((error as NSError).domain) \((error as NSError).code)")") }
            busy = false
        }
    }
    func device() { run("device") { await probe { self.say($0) } } }
    func sample() {
        run("voice") { [self] in
            let s = try await edge.say("The backup project finished its tests. Two of them failed. Shall I look into it?")
            if let v = edge.voice { say("voice: \(v.name), \(tier(v)), first sound \(Int(s.wait)) ms") }
            try await Task.sleep(for: .seconds(s.seconds + 0.3))
        }
    }
    func echo() {
        run("echo") { [self] in
            prompt = "Stay quiet while it talks."
            try await edge.listen()
            let s = try await edge.say(LINE)
            try await Task.sleep(for: .seconds(s.seconds + 0.5))
            quiet = edge.level
            let r = try await edge.stop()
            say("echo: \(r.heard.count) words heard of its own \(words(LINE).count), loudest \(Int(quiet)) dB, first sound \(Int(s.wait)) ms")
            prompt = "Done. Next: Interrupt."
        }
    }
    func barge() {
        run("interrupt") { [self] in
            prompt = "Talk over it: say \u{201C}stop, wait a moment\u{201D}."
            try await edge.listen()
            let s = try await edge.say(LINE)
            let began = ContinuousClock.now
            edge.watch(gate: max(quiet + 6, -45))
            while edge.onset == nil, (ContinuousClock.now - began).ms < s.seconds * 1000 { try await Task.sleep(for: .milliseconds(5)) }
            if let on = edge.onset { edge.player.volume = 0.15; say("interrupt: quieter \(Int((ContinuousClock.now - on).ms)) ms after your voice passed the gate, \(Int((on - began).ms)) ms in") }
            else { say("interrupt: never noticed") }
            try await Task.sleep(for: .seconds(2.5))
            edge.player.stop(); edge.player.volume = 1
            let r = try await edge.stop()
            say("interrupt: \(heardWords(words("stop wait a moment"), r.heard))/4 words heard, \(r.heard.count) in all")
            prompt = "Done. Next: hold the button and talk."
        }
    }
    func press() {
        guard !busy, !holding else { return }
        holding = true; prompt = "Say \u{201C}run the tests in the backup project\u{201D}, then let go."
        run("push to talk") { [self] in
            let asked = ContinuousClock.now
            try await edge.listen()
            let open = (ContinuousClock.now - asked).ms
            edge.chime()
            self.open = true; defer { self.open = false }
            while holding { try await Task.sleep(for: .milliseconds(10)) }
            self.open = false
            let let_go = ContinuousClock.now
            let sound = edge.sound, peak = edge.level, input = edge.input
            let r = try await edge.stop()
            // What tells a short press, a silent microphone and a deaf recognizer apart.
            say("push to talk: held \(Int((let_go - asked).ms)) ms, \(Int(sound.seconds * 1000)) ms of sound, the first after \(sound.first.map { "\(Int(($0 - asked).ms)) ms" } ?? "never"), loudest \(Int(peak)) dB, \(r.heard.count) words in all, \(input)")
            let s = try await edge.say("Okay, asking Claude.")
            say("push to talk: listening after \(Int(open)) ms, \(heardWords(words("run the tests in the backup project"), r.heard))/7 words, final \(Int(r.final)) ms after letting go, first sound \(Int((ContinuousClock.now - let_go).ms)) ms")
            try await Task.sleep(for: .seconds(s.seconds + 0.3))
            prompt = "Done. Run any of them again, with and without headphones."
        }
    }
}

struct BenchView: View {
    @State var bench = Bench()
    @State var voices = bestVoices()
    @State var voice = bestVoices().first?.identifier ?? ""
    var keep: (String) -> Void = { _ in }
    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(bench.prompt).font(.title3.bold()).frame(maxWidth: .infinity, alignment: .leading)
            HStack {
                Button("1 Device") { bench.device() }
                Button("2 Echo") { bench.echo() }
                Button("3 Interrupt") { bench.barge() }
            }.buttonStyle(.bordered).disabled(bench.busy)
            HStack {
                Picker("Voice", selection: $voice) { ForEach(voices, id: \.identifier) { Text("\($0.name) (\($0.language), \(tier($0)))").tag($0.identifier) } }
                Button("Hear it") { bench.sample() }
            }.disabled(bench.busy)
                .onChange(of: voice) { bench.edge.voice = voices.first { $0.identifier == voice } }
            Text(bench.open ? "Listening\u{2026}" : bench.holding ? "Getting ready\u{2026}" : "4 Hold to talk").frame(maxWidth: .infinity, minHeight: 56)
                .background(bench.open ? Color.green.opacity(0.3) : Color.gray.opacity(0.2), in: .rect(cornerRadius: 12))
                .gesture(DragGesture(minimumDistance: 0).onChanged { _ in bench.press() }.onEnded { _ in bench.holding = false })
            ScrollView { Text(bench.lines.joined(separator: "\n")).font(.footnote.monospaced()).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading) }
        }.padding().onAppear { bench.keep = keep }
    }
}
