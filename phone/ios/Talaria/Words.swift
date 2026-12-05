import SwiftUI

/// An agent's Markdown: paragraphs, headings, lists, code and tables, all of it selectable.
struct Words: View {
    let text: String
    private enum Part { case text(String), head(String), code(String, String) }
    private var parts: [Part] {
        var out: [Part] = [], held: [String] = [], code: [String]?, lang = "", table = false
        func flush() {
            let t = held.joined(separator: "\n").trimmingCharacters(in: .newlines)
            if !t.isEmpty { out.append(table ? .code(t, "") : .text(t)) }
            held = []; table = false
        }
        for l in text.components(separatedBy: "\n") {
            let t = l.trimmingCharacters(in: .whitespaces)
            if t.hasPrefix("```") {
                if let c = code { out.append(.code(c.joined(separator: "\n"), lang)); code = nil } else { flush(); code = []; lang = String(t.dropFirst(3)) }
            } else if code != nil { code!.append(l) }
            else if t.hasPrefix("#"), let s = t.firstIndex(of: " "), t[..<s].allSatisfy({ $0 == "#" }) { flush(); out.append(.head(String(t[s...].dropFirst()))) }
            else if t.hasPrefix("|") != table { flush(); table = t.hasPrefix("|"); held.append(l) }
            else if t.isEmpty { flush() }
            else { held.append(t.hasPrefix("- ") || t.hasPrefix("* ") ? l.replacingOccurrences(of: String(t.prefix(2)), with: "•  ", range: l.range(of: String(t.prefix(2)))) : l) }
        }
        if let c = code { out.append(.code(c.joined(separator: "\n"), lang)) }
        flush()
        return out
    }
    private func styled(_ s: String) -> AttributedString {
        var a = (try? AttributedString(markdown: s, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(s)
        for r in a.runs where r.inlinePresentationIntent?.contains(.code) == true {
            a[r.range].backgroundColor = Ink.code
        }
        // Only web and mail links open anything.
        for r in a.runs { if let l = r.link, !["http", "https", "mailto"].contains(l.scheme ?? "") { a[r.range].link = nil } }
        return a
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(Array(parts.enumerated()), id: \.offset) { _, p in
                switch p {
                case .text(let t): Text(styled(t)).lineSpacing(3)
                case .head(let t): Text(styled(t)).font(.headline).padding(.top, 4)
                case .code(let t, let l): CodeBlock(text: t, lang: l)
                }
            }
        }
        .tint(Ink.link).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct CodeBlock: View {
    let text: String
    var lang = ""
    @State private var copied = false
    var body: some View {
        ZStack(alignment: .topTrailing) {
            ScrollView(.horizontal) {
                Text(text).font(.system(size: 13, design: .monospaced)).textSelection(.enabled)
                    .fixedSize().padding(.leading, 12).padding(.trailing, 48).padding(.vertical, 12)
            }
            .scrollIndicators(.hidden)
            Button { UIPasteboard.general.string = text; copied = true } label: {
                Image(systemName: copied ? "checkmark" : "doc.on.doc").font(.footnote).foregroundStyle(Ink.muted).frame(width: 44, height: 40).background(Ink.code)
            }
            .accessibilityLabel(copied ? "Copied" : "Copy")
        }
        .background(Ink.code, in: .rect(cornerRadius: 10)).clipShape(.rect(cornerRadius: 10))
        .overlay(RoundedRectangle(cornerRadius: 10).stroke(Ink.border))
    }
}
