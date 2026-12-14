// The Mac bundle's entry: writes what it found to the file named by its first argument.
import Foundation
let path = CommandLine.arguments.dropFirst().first ?? "/dev/stdout"
FileManager.default.createFile(atPath: path, contents: nil)
let out = FileHandle(forWritingAtPath: path)!
Task { @MainActor in
    await probe { out.write(Data(($0 + "\n").utf8)) }
    out.write(Data("done\n".utf8)); exit(0)
}
RunLoop.main.run()
