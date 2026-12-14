// Phase 0 of ADR 0023: what this device can do, without a microphone or a sound. A fixed sentence is
// synthesised into buffers and handed to the recognizer. Prints counts, timings and states only.
import AVFoundation
import FoundationModels
import Speech

let LINE = "The tests passed in the backup project and two files changed. Do you want me to push the branch now?"

func words(_ s: String) -> [String] {
    s.lowercased().components(separatedBy: CharacterSet.alphanumerics.inverted).filter { !$0.isEmpty }
}

/// How many of `said`'s words were heard, in order (longest common subsequence).
func heardWords(_ said: [String], _ heard: [String]) -> Int {
    var row = [Int](repeating: 0, count: heard.count + 1)
    for s in said {
        var prev = 0
        for (j, h) in heard.enumerated() {
            let keep = row[j + 1]
            row[j + 1] = s == h ? prev + 1 : max(row[j + 1], row[j])
            prev = keep
        }
    }
    return row[heard.count]
}

struct Spoken { var buffers: [AVAudioPCMBuffer] = []; var wordMarks = 0; var first: Double = -1; var total: Double = 0; var audio: Double = 0 }

/// The line as audio, with the word marks a heard cursor needs.
@MainActor func synthesise(_ synth: AVSpeechSynthesizer, _ text: String, _ voice: AVSpeechSynthesisVoice?) async -> Spoken {
    let u = AVSpeechUtterance(string: text); u.voice = voice
    let start = ContinuousClock.now
    return await withCheckedContinuation { c in
        nonisolated(unsafe) var out = Spoken(); nonisolated(unsafe) var done = false
        synth.write(u, toBufferCallback: { b in
            guard !done else { return }
            guard let p = b as? AVAudioPCMBuffer, p.frameLength > 0 else {
                done = true; out.total = (ContinuousClock.now - start).ms; c.resume(returning: out); return
            }
            if out.first < 0 { out.first = (ContinuousClock.now - start).ms }
            out.audio += Double(p.frameLength) / p.format.sampleRate
            out.buffers.append(p)
        }, toMarkerCallback: { m in out.wordMarks += m.filter { $0.mark == .word }.count })
    }
}

extension Duration { var ms: Double { Double(components.seconds) * 1000 + Double(components.attoseconds) / 1e15 } }

func convert(_ b: AVAudioPCMBuffer, _ c: AVAudioConverter) -> AVAudioPCMBuffer? {
    let cap = AVAudioFrameCount(Double(b.frameLength) * c.outputFormat.sampleRate / c.inputFormat.sampleRate) + 64
    guard let out = AVAudioPCMBuffer(pcmFormat: c.outputFormat, frameCapacity: cap) else { return nil }
    var given = false
    c.convert(to: out, error: nil) { _, s in
        if given { s.pointee = .noDataNow; return nil }
        given = true; s.pointee = .haveData; return b
    }
    return out.frameLength > 0 ? out : nil
}

@MainActor func probe(_ say: @escaping (String) -> Void) async {
    let locale = Locale(identifier: "en-US")
    say("system: \(ProcessInfo.processInfo.operatingSystemVersionString)")
    say("SpeechTranscriber available: \(SpeechTranscriber.isAvailable)")
    let supported = await SpeechTranscriber.supportedLocale(equivalentTo: locale)
    say("SpeechTranscriber en-US supported: \(supported != nil)")
    say("SFSpeechRecognizer on-device: \(SFSpeechRecognizer(locale: locale)?.supportsOnDeviceRecognition ?? false)")
    switch SystemLanguageModel.default.availability {
    case .available: say("Foundation Model: available")
    case .unavailable(let why): say("Foundation Model: unavailable (\(why))")
    }
    let synth = AVSpeechSynthesizer()
    let voice = AVSpeechSynthesisVoice(language: "en-US")
    var spoken = Spoken()
    for i in 1...3 {
        spoken = await synthesise(synth, LINE, voice)
        say("synthesis \(i): first audio \(Int(spoken.first)) ms, all \(Int(spoken.total)) ms for \(String(format: "%.1f", spoken.audio)) s, word marks \(spoken.wordMarks)/\(words(LINE).count)")
    }
    guard SpeechTranscriber.isAvailable, let supported else { say("recognition: skipped"); return }
    let t = SpeechTranscriber(locale: supported, transcriptionOptions: [], reportingOptions: [.volatileResults, .fastResults], attributeOptions: [.audioTimeRange, .transcriptionConfidence])
    var status = await AssetInventory.status(forModules: [t])
    say("speech model: \(status)")
    if status != .installed {
        // Apple's own model, kept by the system and shared by every app.
        let start = ContinuousClock.now
        do { try await AssetInventory.assetInstallationRequest(supporting: [t])?.downloadAndInstall() }
        catch { say("model download failed: \((error as NSError).domain) \((error as NSError).code)") }
        status = await AssetInventory.status(forModules: [t])
        say("speech model after asking: \(status), \(Int((ContinuousClock.now - start).ms / 1000)) s")
    }
    guard status == .installed else { say("recognition: skipped, the model is not on this device"); return }
    do {
        guard let format = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [t]), let from = spoken.buffers.first?.format,
              let conv = AVAudioConverter(from: from, to: format) else { say("recognition: no format"); return }
        let (input, feed) = AsyncStream<AnalyzerInput>.makeStream()
        let analyzer = SpeechAnalyzer(modules: [t])
        try await analyzer.prepareToAnalyze(in: format)
        try await analyzer.start(inputSequence: input)
        let start = ContinuousClock.now
        let reader = Task { () -> (String, Double, Int) in
            var text = "", first = -1.0, partial = 0
            for try await r in t.results {
                if first < 0 { first = (ContinuousClock.now - start).ms }
                if r.isFinal { text += String(r.text.characters) } else { partial += 1 }
            }
            return (text, first, partial)
        }
        // At the speed it would be spoken, so the timings mean something.
        for b in spoken.buffers {
            if let o = convert(b, conv) { feed.yield(AnalyzerInput(buffer: o)) }
            try await Task.sleep(for: .seconds(Double(b.frameLength) / b.format.sampleRate))
        }
        feed.finish()
        let end = ContinuousClock.now
        try await analyzer.finalizeAndFinishThroughEndOfInput()
        let (text, first, partial) = try await reader.value
        let said = words(LINE), heard = words(text)
        say("recognition: \(heardWords(said, heard))/\(said.count) words, first partial \(Int(first)) ms, \(partial) partials, final \(Int((ContinuousClock.now - end).ms)) ms after the end")
    } catch { say("recognition failed: \((error as NSError).domain) \((error as NSError).code)") }
}
