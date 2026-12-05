import Foundation
import Network

/// Plain sockets over the app's own Tailscale. Blocking calls, for background queues.
enum Wire {
    private static let paths = NWPathMonitor()
    /// Tells Tailscale which network the phone is on, now and whenever it changes; `changed` hears its name.
    static func watchNetwork(_ changed: @escaping @Sendable (String) -> Void) {
        paths.pathUpdateHandler = { p in
            let i = p.availableInterfaces.first { [.wifi, .cellular, .wiredEthernet].contains($0.type) }
            if p.status == .satisfied, let i { i.name.withCString { link_network(UnsafeMutablePointer(mutating: $0)) } }
            changed(p.status != .satisfied ? "None" : i?.type == .cellular ? "Cellular" : i?.type == .wifi ? "Wi-Fi" : "Other")
        }
        paths.start(queue: DispatchQueue(label: "network"))
    }
    static func start(control: String?) -> Bool {
        let dir = URL.applicationSupportDirectory.appending(path: "tailscale")
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [.protectionKey: FileProtectionType.completeUntilFirstUserAuthentication])
        return dir.path.withCString { d in (control ?? "").withCString { c in link_start(UnsafeMutablePointer(mutating: d), UnsafeMutablePointer(mutating: c)) == 0 } }
    }
    static func status() -> (state: String, url: URL?, why: String) {
        guard let p = link_status() else { return ("", nil, "") }
        defer { free(p) }
        let j = (try? JSONSerialization.jsonObject(with: Data(String(cString: p).utf8))) as? [String: String]
        return (j?["state"] ?? "", j?["url"].flatMap { $0.hasPrefix("https://") || $0.hasPrefix("http://127.0.0.1") ? URL(string: $0) : nil }, j?["why"] ?? "")
    }
    static func dial(_ a: String) -> Int32? {
        let fd = a.withCString { link_dial(UnsafeMutablePointer(mutating: $0), 20) }
        guard fd >= 0 else { return nil }
        var on: Int32 = 1
        setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &on, socklen_t(MemoryLayout<Int32>.size))
        return fd
    }
    static func write(_ fd: Int32, _ d: Data) -> Bool {
        d.withUnsafeBytes { p in
            var at = 0
            while at < p.count {
                let n = Darwin.write(fd, p.baseAddress! + at, p.count - at)
                if n <= 0 { return false }
                at += n
            }
            return true
        }
    }
    static func json(_ v: [String: Any]) -> Data { ((try? JSONSerialization.data(withJSONObject: v)) ?? Data()) + Data([10]) }
    /// Reads, keeping what came after a line for the next call.
    final class Reader {
        let fd: Int32
        private var held = Data()
        init(_ fd: Int32) { self.fd = fd }
        private func more() -> Bool {
            var b = [UInt8](repeating: 0, count: 64 * 1024)
            let n = Darwin.read(fd, &b, b.count)
            if n > 0 { held.append(contentsOf: b[0..<n]) }
            return n > 0
        }
        func line() -> Data? {
            var from = held.startIndex
            while true {
                if let i = held[from...].firstIndex(of: 10) {
                    let l = Data(held[held.startIndex..<i])
                    held = Data(held[(i + 1)...])
                    return l
                }
                let seen = held.count
                guard seen < 64 << 20, more() else { return nil }
                from = held.startIndex + seen
            }
        }
        func bytes(_ n: Int) -> [UInt8]? {
            while held.count < n { guard more() else { return nil } }
            let b = [UInt8](held.prefix(n))
            held = Data(held.dropFirst(n))
            return b
        }
    }
}
