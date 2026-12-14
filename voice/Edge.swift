// The microphone and the speaker, for one conversation at a time. Sound stays in here: what leaves is text,
// timings and counts. Nothing is written to disk or logged.
import AVFoundation
import CoreAudio
import Speech

/// Milliseconds on the clock the whole Mac shares (`mach_absolute_time`), which Talaria reads too. Consent
/// compares when a line ended with when an answer began, so both must come from one clock.
func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds / 1_000_000 }

/// What the microphone's thread hands over, guarded by one lock.
final class Ear: @unchecked Sendable {
    private let lock = NSLock()
    private var feed: AsyncStream<AVAudioPCMBuffer>.Continuation?
    private var peak: Float = -120, seconds = 0.0
    func open(_ f: AsyncStream<AVAudioPCMBuffer>.Continuation) { lock.withLock { feed = f; peak = -120; seconds = 0 } }
    /// The loudest moment and how much sound there was.
    func close() -> (peak: Float, seconds: Double) {
        lock.withLock { feed?.finish(); feed = nil; return (peak, seconds) }
    }
    func take(_ b: AVAudioPCMBuffer) {
        // Nothing is kept, or even looked at, unless the button is held.
        guard lock.withLock({ feed != nil }), let src = b.floatChannelData?[0], b.frameLength > 0,
              let f = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: b.format.sampleRate, channels: 1, interleaved: false),
              let m = AVAudioPCMBuffer(pcmFormat: f, frameCapacity: b.frameLength) else { return }
        m.frameLength = b.frameLength
        var sum: Float = 0
        // Voice processing may hand over several channels; the first is the processed one.
        for i in 0..<Int(b.frameLength) { m.floatChannelData![0][i] = src[i]; sum += src[i] * src[i] }
        let db = 10 * log10(max(sum / Float(b.frameLength), 1e-12))
        lock.withLock { peak = max(peak, db); seconds += Double(b.frameLength) / b.format.sampleRate; _ = feed?.yield(m) }
    }
}

/// A line made into sound, with how far into the text each moment of it is.
struct Spoken {
    var sound: AVAudioPCMBuffer
    /// (frame, characters of the line spoken once that frame is past)
    var marks: [(frame: Int64, upto: Int)]
}

@MainActor final class Edge {
    enum Trouble: Error { case refused, noSpeech, noSound }
    let tell: ([String: Any]) -> Void
    var voice: AVSpeechSynthesisVoice?
    private var engine = AVAudioEngine(), player = AVAudioPlayerNode(), bell = AVAudioPlayerNode()
    private let synth = AVSpeechSynthesizer(), ear = Ear()
    private var awake = false, waking: Task<Void, Error>?, watcher: NSObjectProtocol?
    private var line: (id: Int, spoken: Spoken, told: Int, secret: Bool)?
    private var making: (id: Int, task: Task<Void, Never>)?
    private var held = false, turn = 0
    private var began: UInt64 = 0
    private var lastUse: UInt64 = 0

    init(tell: @escaping ([String: Any]) -> Void) {
        self.tell = tell
        // Talaria decides by this what may be read aloud, so it hears of every change, voice on or off.
        tell(["private": Route.output().isPrivate])
        Route.watch { [weak self] in
            tell(["private": Route.output().isPrivate])
            self?.unmuffled()
        }
        Task { [weak self] in
            while true { try? await Task.sleep(for: .milliseconds(40)); self?.beat() }
        }
    }

    // ---- the engine

    /// Gets the devices ready. The first time, and after a rest, a Bluetooth headset drops what is played while it
    /// turns its microphone on, and nothing says when it is through: so wait.
    func wake() async throws {
        lastUse = now()
        if awake, engine.isRunning { return }
        if let w = waking { return try await w.value }
        let w = Task { [self] in
            guard await AVAudioApplication.requestRecordPermission() else { throw Trouble.refused }
            tell(["state": "preparing"])
            try build()
            // Loading a premium voice takes about two seconds: pay for it here, in the same wait.
            async let warm: Void = warmUp()
            try await Task.sleep(for: .milliseconds(Route.output().bluetooth ? 1500 : 250))
            await warm
            awake = true
            lastUse = now()
            tell(["private": Route.output().isPrivate])
            tell(["state": "ready"])
        }
        waking = w
        defer { waking = nil }
        do { try await w.value } catch { rest(); throw error }
    }
    private func warmUp() async { _ = await synthesise("Ready.") }

    private func build() throws {
        if let w = watcher { NotificationCenter.default.removeObserver(w) }
        engine.stop()
        var last: Error = Trouble.noSound
        // Voice processing takes the echo out of what is heard. Some pairs of devices refuse it, and holding a button
        // works without: nothing is played while it is held.
        for processed in [true, false] {
            engine = AVAudioEngine(); player = AVAudioPlayerNode(); bell = AVAudioPlayerNode()
            if processed {
                do { try engine.inputNode.setVoiceProcessingEnabled(true) } catch { last = error; continue }
                // Other programs' sound stays as it is.
                engine.inputNode.voiceProcessingOtherAudioDuckingConfiguration = .init(enableAdvancedDucking: false, duckingLevel: .min)
            }
            let input = engine.inputNode.outputFormat(forBus: 0)
            guard input.sampleRate > 0, input.channelCount > 0 else { last = Trouble.noSound; continue }
            let mono = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1)!
            for n in [player, bell] { engine.attach(n); engine.connect(n, to: engine.mainMixerNode, format: mono) }
            let ear = ear
            engine.inputNode.installTap(onBus: 0, bufferSize: 1024, format: input) { b, _ in ear.take(b) }
            var tried: [Double] = []
            // With voice processing the output must run at the device's own rate: left alone the mixer asks for
            // 44.1 kHz, and a Bluetooth headset (24 kHz both ways) refuses to start (-10875).
            for r in [input.sampleRate, 48000, 24000, 16000, 44100] where !tried.contains(r) {
                tried.append(r)
                engine.connect(engine.mainMixerNode, to: engine.outputNode, format: AVAudioFormat(standardFormatWithSampleRate: r, channels: 1))
                engine.prepare()
                do { try engine.start() } catch { last = error; continue }
                if muted { engine.mainMixerNode.outputVolume = 0 }
                watcher = NotificationCenter.default.addObserver(forName: .AVAudioEngineConfigurationChange, object: engine, queue: .main) { [weak self] _ in
                    MainActor.assumeIsolated { self?.changed() }
                }
                return
            }
        }
        throw last
    }
    /// For the self-test: everything but the sound.
    var muted = false

    /// The headphones went: what was meant for them alone is dropped, never played from a speaker.
    private func unmuffled() {
        guard !Route.output().isPrivate else { return }
        if let l = line, l.secret { line = nil; player.stop(); tell(["cut": l.id]) }
    }

    /// Headphones came or went: start over on the new devices. A line being spoken starts again from its beginning,
    /// so that none of it counts as heard that was not.
    private func changed() {
        guard awake, !engine.isRunning else { return }
        awake = false
        let again = line
        line = nil
        if held { held = false; turn += 1; _ = ear.close(); tell(["nothing": "device", "at": now()]) }
        Task {
            do { try await wake(); if let l = again { play(l.id, l.spoken, l.secret) } } catch { fail(error) }
        }
    }

    /// Lets go of the devices: the microphone's light goes out and headphones sound normal again.
    func rest() {
        making?.task.cancel(); making = nil
        line = nil; held = false; turn += 1; _ = ear.close()
        if let w = watcher { NotificationCenter.default.removeObserver(w); watcher = nil }
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
        engine = AVAudioEngine()
        awake = false
        tell(["state": "resting"])
    }
    func fail(_ e: Error) {
        let why = switch e { case Trouble.refused: "microphone"; case Trouble.noSpeech: "speech"; default: "sound" }
        tell(["state": "failed", "why": why, "code": (e as NSError).code])
    }

    // ---- listening

    /// The button went down. Sound is taken from the moment the devices are ready, and the chime says so.
    func listen() {
        guard !held else { return }
        held = true; turn += 1
        let mine = turn
        began = now()
        player.pause()
        Task {
            do {
                try await wake()
                guard held, turn == mine else { return }
                let (stream, feed) = AsyncStream<AVAudioPCMBuffer>.makeStream()
                ear.open(feed)
                chime()
                tell(["state": "listening"])
                try await recognise(stream, turn: mine)
            } catch {
                if turn == mine { held = false; _ = ear.close(); fail(error); tell(["nothing": "failed", "at": now()]) }
            }
        }
    }

    /// The button came up: the last word is still on its way, so listen a moment longer.
    func release() {
        guard held else { return }
        let mine = turn
        Task {
            try? await Task.sleep(for: .milliseconds(250))
            guard held, turn == mine else { return }
            held = false
            lastUse = now()
            let (peak, seconds) = ear.close()
            // Let go before it was listening, or a microphone that gives silence.
            let why = seconds < 0.35 ? "short" : peak < -65 ? "silent" : nil
            if let why { turn += 1; tell(["nothing": why, "at": now()]) }
        }
    }

    private func recognise(_ sound: AsyncStream<AVAudioPCMBuffer>, turn mine: Int) async throws {
        guard let l = await SpeechTranscriber.supportedLocale(equivalentTo: Locale.current) else { throw Trouble.noSpeech }
        // The whole utterance at once: the fast results lose first words ("run it" becomes "it").
        let t = SpeechTranscriber(locale: l, transcriptionOptions: [], reportingOptions: [], attributeOptions: [.transcriptionConfidence])
        guard let to = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [t]) else { throw Trouble.noSpeech }
        let (input, feed) = AsyncStream<AnalyzerInput>.makeStream()
        let a = SpeechAnalyzer(modules: [t])
        try await a.start(inputSequence: input)
        let reader = Task {
            var text = "", sure = 1.0
            for try await r in t.results where r.isFinal {
                text += String(r.text.characters)
                // The least certain word decides, and a word without a figure counts as a guess.
                for run in r.text.runs where !r.text[run.range].characters.allSatisfy(\.isWhitespace) { sure = min(sure, run.transcriptionConfidence ?? 0) }
            }
            return (text, sure)
        }
        var conv: AVAudioConverter?
        for await b in sound {
            if conv?.inputFormat != b.format { conv = AVAudioConverter(from: b.format, to: to) }
            if let conv, let o = convert(b, conv) { feed.yield(AnalyzerInput(buffer: o)) }
        }
        let ended = now()
        feed.finish()
        try await a.finalizeAndFinishThroughEndOfInput()
        let (text, sure) = try await reader.value
        guard turn == mine else { return }
        if text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return tell(["nothing": "unclear", "at": now()]) }
        tell(["heard": text, "confidence": text.isEmpty ? 0 : sure, "began": began, "ended": ended, "at": now()])
    }

    // ---- speaking

    func say(_ id: Int, _ text: String, secret: Bool = false, voice: AVSpeechSynthesisVoice? = nil) {
        making?.task.cancel(); line = nil; player.stop()
        making = (id, Task {
            do {
                try await wake()
                guard let s = await synthesise(text, voice) else { throw Trouble.noSound }
                guard !Task.isCancelled, making?.id == id else { return }
                making = nil
                play(id, s, secret)
            } catch { if !Task.isCancelled { making = nil; fail(error) } }
        })
    }
    private func play(_ id: Int, _ s: Spoken, _ secret: Bool) {
        player.stop()
        if secret, !Route.output().isPrivate { return tell(["cut": id]) }
        line = (id, s, 0, secret)
        player.scheduleBuffer(s.sound, at: nil, completionHandler: nil)
        lastUse = now()
        if !held { player.play() }
        tell(["speaking": id])
    }
    /// Quiet while the button is held: it stops where it is, so what is played meanwhile is nothing.
    func duck(_ id: Int) { if line?.id == id { player.pause() } }
    func resume(_ id: Int) { if line?.id == id { player.play() } }
    func hush(_ id: Int) {
        if making?.id == id { making?.task.cancel(); making = nil }
        if line?.id == id { line = nil; player.stop() }
    }

    /// How far the line has been heard, from the player's own position less what is still on its way to the ear.
    /// A buffer's completion is no measure: it comes when the sound was handed over.
    private func beat() {
        if let l = line, player.isPlaying, engine.isRunning, let t = player.lastRenderTime, let p = player.playerTime(forNodeTime: t) {
            let late = engine.outputNode.presentationLatency + engine.mainMixerNode.outputPresentationLatency
            let at = Int64(Double(p.sampleTime) * l.spoken.sound.format.sampleRate / p.sampleRate) - Int64(late * l.spoken.sound.format.sampleRate)
            lastUse = now()
            if at >= Int64(l.spoken.sound.frameLength) {
                line = nil; player.stop()
                return tell(["finished": l.id, "at": now()])
            }
            let upto = l.spoken.marks.last { $0.frame <= at }?.upto ?? 0
            if upto > l.told { line?.told = upto; tell(["played": l.id, "upto": upto]) }
        }
        // Nobody spoke for a while: give the headphones back. The next line or press wakes them.
        if awake, !held, line == nil, making == nil, waking == nil, now() - lastUse > Edge.idle { rest() }
    }
    static let idle: UInt64 = 30_000

    /// Two soft rising notes: it is listening now, for someone who is not looking at the screen.
    private func chime() {
        guard let f = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1),
              let b = AVAudioPCMBuffer(pcmFormat: f, frameCapacity: 4800), let d = b.floatChannelData?[0] else { return }
        b.frameLength = 4800
        for i in 0..<4800 {
            let n = i % 2400, t = Float(n) / 24000, hz: Float = i < 2400 ? 660 : 880
            d[i] = 0.2 * sin(2 * .pi * hz * t) * sin(.pi * Float(n) / 2400)
        }
        bell.stop(); bell.scheduleBuffer(b, at: nil, completionHandler: nil); bell.play()
    }

    /// The line as one piece of 24 kHz sound. A word counts as heard where the next one starts.
    func synthesise(_ text: String, _ other: AVSpeechSynthesisVoice? = nil) async -> Spoken? {
        let u = AVSpeechUtterance(string: text); u.voice = other ?? voice ?? Voices.best()
        var pieces: [AVAudioPCMBuffer] = [], words: [(Int64, NSRange)] = []
        await withCheckedContinuation { (c: CheckedContinuation<Void, Never>) in
            nonisolated(unsafe) var done = false
            synth.write(u, toBufferCallback: { b in
                guard !done else { return }
                guard let p = b as? AVAudioPCMBuffer, p.frameLength > 0 else { done = true; return c.resume() }
                pieces.append(p)
            }, toMarkerCallback: { m in
                words += m.filter { $0.mark == .word }.map { (Int64($0.byteSampleOffset), $0.textRange) }
            })
        }
        guard let from = pieces.first?.format, let to = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1),
              let conv = AVAudioConverter(from: from, to: to) else { return nil }
        let frames = pieces.reduce(0) { $0 + Int($1.frameLength) }
        guard let whole = AVAudioPCMBuffer(pcmFormat: from, frameCapacity: AVAudioFrameCount(frames)) else { return nil }
        for p in pieces { append(p, to: whole) }
        guard let sound = convert(whole, conv, last: true) else { return nil }
        let ratio = 24000 / from.sampleRate, size = Int64(max(from.streamDescription.pointee.mBytesPerFrame, 1))
        let ns = text as NSString
        let starts = words.sorted { $0.0 < $1.0 }
        var marks: [(Int64, Int)] = []
        for (i, w) in starts.enumerated() {
            let end = i + 1 < starts.count ? Int64(Double(starts[i + 1].0 / size) * ratio) : Int64(sound.frameLength)
            let upto = min(NSMaxRange(w.1), ns.length)
            // Rust counts characters as Unicode scalars.
            marks.append((end, ns.substring(to: upto).unicodeScalars.count))
        }
        return Spoken(sound: sound, marks: marks)
    }
}

func append(_ p: AVAudioPCMBuffer, to w: AVAudioPCMBuffer) {
    let size = Int(p.format.streamDescription.pointee.mBytesPerFrame)
    let from = UnsafeMutableAudioBufferListPointer(p.mutableAudioBufferList), to = UnsafeMutableAudioBufferListPointer(w.mutableAudioBufferList)
    for (a, b) in zip(from, to) {
        if let s = a.mData, let d = b.mData { memcpy(d + Int(w.frameLength) * size, s, Int(p.frameLength) * size) }
    }
    w.frameLength += p.frameLength
}

func convert(_ b: AVAudioPCMBuffer, _ c: AVAudioConverter, last: Bool = false) -> AVAudioPCMBuffer? {
    let cap = AVAudioFrameCount(Double(b.frameLength) * c.outputFormat.sampleRate / c.inputFormat.sampleRate) + 1024
    guard let out = AVAudioPCMBuffer(pcmFormat: c.outputFormat, frameCapacity: cap) else { return nil }
    var given = false
    c.convert(to: out, error: nil) { _, s in
        if given { s.pointee = last ? .endOfStream : .noDataNow; return nil }
        given = true; s.pointee = .haveData; return b
    }
    return out.frameLength > 0 ? out : nil
}

enum Voices {
    /// This Mac's voices in the person's language, best first; joke voices left out.
    static func all() -> [AVSpeechSynthesisVoice] {
        let lang = Locale.current.language.languageCode?.identifier ?? "en"
        let basic = AVSpeechSynthesisVoice(language: Locale.current.identifier(.bcp47))
        return AVSpeechSynthesisVoice.speechVoices()
            .filter { $0.language.hasPrefix(lang) && !$0.voiceTraits.contains(.isNoveltyVoice) }
            .sorted { a, b in
                if a.quality != b.quality { return a.quality.rawValue > b.quality.rawValue }
                // Then the person's own region, then the system's usual voice.
                let (x, y) = (a.language == basic?.language, b.language == basic?.language)
                if x != y { return x }
                if (a.identifier == basic?.identifier) != (b.identifier == basic?.identifier) { return a.identifier == basic?.identifier }
                return a.name < b.name
            }
    }
    static func named(_ id: String) -> AVSpeechSynthesisVoice? { all().first { $0.identifier == id } }
    static func best() -> AVSpeechSynthesisVoice? { all().first }
    static func list() -> [[String: Any]] {
        all().map { v in
            ["id": v.identifier, "name": v.name, "language": v.language,
             "tier": v.voiceTraits.contains(.isPersonalVoice) ? "personal" : v.quality == .premium ? "premium" : v.quality == .enhanced ? "enhanced" : "basic"]
        }
    }
}

/// Where sound goes now, as the system's default.
struct Route {
    var bluetooth = false
    /// Only where the hardware says it is headphones. Anything unclear (a dock's jack, a Bluetooth speaker) is not.
    var isPrivate = false

    static func output() -> Route {
        var r = Route(), id = AudioDeviceID(0)
        guard get(AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyDefaultOutputDevice, &id) else { return r }
        var transport = UInt32(0)
        _ = get(id, kAudioDevicePropertyTransportType, &transport)
        r.bluetooth = transport == kAudioDeviceTransportTypeBluetooth || transport == kAudioDeviceTransportTypeBluetoothLE
        var source = UInt32(0)
        _ = get(id, kAudioDevicePropertyDataSource, &source, kAudioObjectPropertyScopeOutput)
        var a = AudioObjectPropertyAddress(mSelector: kAudioDevicePropertyStreams, mScope: kAudioObjectPropertyScopeOutput, mElement: 0)
        var n = UInt32(0)
        AudioObjectGetPropertyDataSize(id, &a, 0, nil, &n)
        var streams = [AudioStreamID](repeating: 0, count: Int(n) / 4)
        AudioObjectGetPropertyData(id, &a, 0, nil, &n, &streams)
        let heads = streams.contains { s in
            var kind = UInt32(0)
            return get(s, kAudioStreamPropertyTerminalType, &kind) && kind == kAudioStreamTerminalTypeHeadphones
        }
        // A dock calls its line out headphones too, so USB's word is not taken.
        r.isPrivate = (heads && r.bluetooth) || source == 0x6864706E // 'hdpn'
        return r
    }
    static func watch(_ f: @escaping @MainActor () -> Void) {
        for s in [kAudioHardwarePropertyDefaultOutputDevice, kAudioHardwarePropertyDefaultInputDevice] {
            var a = AudioObjectPropertyAddress(mSelector: s, mScope: kAudioObjectPropertyScopeGlobal, mElement: 0)
            AudioObjectAddPropertyListenerBlock(AudioObjectID(kAudioObjectSystemObject), &a, .main) { _, _ in MainActor.assumeIsolated { f() } }
        }
    }
    private static func get<T: FixedWidthInteger>(_ o: AudioObjectID, _ s: AudioObjectPropertySelector, _ v: inout T, _ scope: AudioObjectPropertyScope = kAudioObjectPropertyScopeGlobal) -> Bool {
        var a = AudioObjectPropertyAddress(mSelector: s, mScope: scope, mElement: 0), n = UInt32(MemoryLayout<T>.size)
        return withUnsafeMutablePointer(to: &v) { AudioObjectGetPropertyData(o, &a, 0, nil, &n, $0) } == noErr
    }
}
