import Foundation

// What the Mac says (talaria_core::phone). Anything missing or new is let through: the two update apart.

struct At: Hashable, Codable { let p: String; let id: String; var json: [String: Any] { ["p": p, "id": id] } }

struct Profile: Codable, Hashable, Identifiable {
    let p: String, name: String
    var machine: String? = nil, on: Bool? = nil
    var id: String { p }
    var label: String { [name == "default" ? nil : name, machine ?? (name == "default" ? "This Mac" : nil)].compactMap { $0 }.joined(separator: " · ") }
}
struct Item: Codable, Hashable, Identifiable {
    let p: String, id: String, state: String, title: String
    var at: Double, why: String? = nil, new: Bool? = nil, project: String? = nil, text: String? = nil
    /// Its ESP Buddy character's face, by name (`face` asks the Mac for the picture).
    var face: String? = nil
    var key: At { At(p: p, id: id) }
}
struct Project: Codable, Hashable, Identifiable {
    let p: String, id: String, name: String
    var at: Double, icon: String? = nil, color: String? = nil, path: String? = nil, home: Bool? = nil
    var key: At { At(p: p, id: id) }
}
struct Term: Codable, Hashable, Identifiable {
    let id: String, panes: [String], p: String, title: String, state: String
    var label: String? = nil, new: Bool? = nil, why: String? = nil, project: String? = nil, face: String? = nil
}
struct Art: Codable, Hashable, Identifiable {
    let p: String, id: String, title: String, kind: String
    var at: Double, pinned: Bool? = nil, project: String? = nil
    var key: At { At(p: p, id: id) }
}
struct Home: Codable {
    var profiles: [Profile] = [], sessions: [Item] = [], projects: [Project] = [], terminals: [Term] = [], artifacts: [Art] = []
}
struct Prompt: Codable, Hashable, Identifiable {
    let id: String, gen: Int64, kind: String, choices: [String], many: Bool, busy: Bool
    var command: String? = nil, about: String? = nil, question: String? = nil
}
struct Line: Codable, Hashable, Identifiable {
    let k: UInt64, t: String
    var text: String? = nil, sent: String? = nil, name: String? = nil, about: String? = nil, args: String? = nil, diff: String? = nil, output: String? = nil
    var took: Double? = nil, failed: Bool? = nil, running: Bool? = nil
    var id: UInt64 { k }
}
struct Session: Codable {
    let p: String, id: String
    var ready: Bool, running: Bool, state: String, order: [UInt64], rows: [Line], prompts: [Prompt]
    var photos: Int, earlier: Int, title: String? = nil, model: String? = nil, cwd: String? = nil, status: String? = nil, error: String? = nil
}
struct Task1: Codable, Identifiable, Hashable {
    let id: String, name: String, schedule: String, state: String, enabled: Bool, running: Bool
    var last: String? = nil, next: String? = nil, error: String? = nil
}

/// The pairing: where the Mac is, and this phone's token. In the keychain, on this device only.
struct Pairing: Codable {
    var address: String, token: String
    private static let item: [String: Any] = [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: "dev.trimeego.talaria.phone", kSecAttrAccount as String: "pairing"]
    static func load() -> Pairing? {
        var q = item; q[kSecReturnData as String] = true
        var r: CFTypeRef? = nil
        guard SecItemCopyMatching(q as CFDictionary, &r) == errSecSuccess, let d = r as? Data else { return nil }
        return try? JSONDecoder().decode(Pairing.self, from: d)
    }
    static func keep(_ p: Pairing?) {
        SecItemDelete(item as CFDictionary)
        guard let p, let d = try? JSONEncoder().encode(p) else { return }
        var q = item
        q[kSecValueData as String] = d
        q[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        SecItemAdd(q as CFDictionary, nil)
    }
}
struct Code: Decodable { let a: String; let s: String }

/// Where the app opens: what needs help; else the latest session, if active in the last hour; else projects.
enum Opening: Equatable {
    case now, session(At), projects
    static func choose(_ h: Home, now: Double) -> Opening {
        let help = { (s: String) in s == "needs" || s == "failed" }
        if h.sessions.contains(where: { help($0.state) }) || h.terminals.contains(where: { help($0.state) }) { return .now }
        if let s = h.sessions.max(by: { $0.at < $1.at }), now - s.at < 3600 { return .session(s.key) }
        return .projects
    }
}
