import SwiftUI

/// Results also go to the app's own Documents folder (numbers only), to be read after the run.
@main struct LiveApp: App {
    var body: some Scene {
        WindowGroup("Voice Probe") {
            BenchView { line in
                let f = URL.documentsDirectory.appending(path: "voice-probe.txt")
                #if os(macOS)
                let to = ProcessInfo.processInfo.arguments.dropFirst().first.map { URL(filePath: $0) } ?? f
                #else
                let to = f
                #endif
                var d = (try? Data(contentsOf: to)) ?? Data()
                d.append(Data((line + "\n").utf8)); try? d.write(to: to)
            }
            #if os(macOS)
            .frame(width: 560, height: 440)
            #endif
        }
    }
}
