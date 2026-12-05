import SwiftUI

/// Talaria's colours, as on the Mac: one meaning each, in dark and in light.
enum Ink {
    static func two(_ dark: UInt32, _ light: UInt32) -> Color {
        Color(UIColor { t in
            let v = t.userInterfaceStyle == .light ? light : dark
            return UIColor(red: CGFloat(v >> 16 & 255) / 255, green: CGFloat(v >> 8 & 255) / 255, blue: CGFloat(v & 255) / 255, alpha: 1)
        })
    }
    static let bg = two(0x0b1b3a, 0xfafbfd), side = two(0x091630, 0xf0f3f8), panel = two(0x13274a, 0xe6ecf5)
    static let border = two(0x213861, 0xd0d9e7), text = two(0xe8edf5, 0x172033), muted = two(0x8f9eb8, 0x5b6880)
    /// Something needs the user.
    static let accent = two(0xff7a1a, 0xa84606)
    static let code = two(0x071126, 0xf1f4f9), user = two(0x193058, 0xdde6f6)
    static let error = two(0xf25c5c, 0xc23434), ok = two(0x59c785, 0x1a7040), working = two(0x5cc7ff, 0x1769c2)
    static let link = two(0x8cb8ff, 0x1d5bc2)
    static func of(_ hex: String?) -> Color {
        guard let hex, hex.hasPrefix("#"), let v = UInt32(hex.dropFirst(), radix: 16) else { return muted }
        return Color(red: Double(v >> 16 & 255) / 255, green: Double(v >> 8 & 255) / 255, blue: Double(v & 255) / 255)
    }
}

/// A quiet filled button, 44 points tall: choices, not the one thing to do.
struct Plain: ButtonStyle {
    var wide = true
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.font(.subheadline.weight(.medium)).foregroundStyle(Ink.text)
            .padding(.horizontal, 14).padding(.vertical, 8)
            .frame(maxWidth: wide ? .infinity : nil, minHeight: 44)
            .background(Ink.user, in: .rect(cornerRadius: 10))
            .overlay(RoundedRectangle(cornerRadius: 10).stroke(Ink.border))
            .opacity(configuration.isPressed ? 0.6 : 1)
    }
}

func ago(_ at: Double) -> String {
    guard at > 1e9 else { return "" }
    let s = max(0, Date().timeIntervalSince1970 - at)
    switch s {
    case ..<60: return "Now"
    case ..<3600: return "\(Int(s / 60)) min ago"
    case ..<86400: return "\(Int(s / 3600)) h ago"
    case ..<172800: return "Yesterday"
    default: return Date(timeIntervalSince1970: at).formatted(.dateTime.month(.abbreviated).day())
    }
}
