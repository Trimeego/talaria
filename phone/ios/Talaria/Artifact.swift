import SwiftUI
import WebKit

struct ArtifactScreen: View {
    let art: Art
    private enum Body1 { case page(String), words(String), pdf(Data) }
    @State private var content: Body1?
    @State private var failed: String?
    @State private var file: URL?
    @Environment(Store.self) private var store
    var body: some View {
        Group {
            switch content {
            case .page(let h): Untrusted(html: h, pdf: nil).ignoresSafeArea(edges: .bottom)
            case .pdf(let d): Untrusted(html: nil, pdf: d).ignoresSafeArea(edges: .bottom)
            case .words(let t): ScrollView { Words(text: t).padding(16).frame(maxWidth: 720).frame(maxWidth: .infinity) }
            case nil: if let failed { VStack(spacing: 14) { Text(failed).foregroundStyle(Ink.muted); Button("Try again") { Task { await load() } }.buttonStyle(Plain(wide: false)) } } else { ProgressView() }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity).background(Ink.bg)
        .navigationTitle(art.title).navigationSubtitle(ago(art.at)).navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if let file { ToolbarItem { ShareLink(item: file) } }
            ToolbarItem {
                Button("Ask for a change", systemImage: "square.and.pencil") {
                    store.sheet = .say(store.home.projects.first { $0.p == art.p && $0.id == art.project }, "Update the artifact “\(art.title)” (\(art.id)): ")
                }
            }
        }
        .task(id: art.at) { await load() }
        .onDisappear { if let file { try? FileManager.default.removeItem(at: file) } }
    }
    private func load() async {
        failed = nil
        do {
            let r = try await store.ask("artifact", ["at": art.key.json])
            let (data, ext): (Data, String)
            if let p = r["page"] as? String {
                // This phone's width, unless the page says its own.
                let csp = "<meta http-equiv=\"Content-Security-Policy\""
                content = .page(p.replacingOccurrences(of: csp, with: "<meta name=\"viewport\" content=\"width=device-width\">" + csp, range: p.range(of: csp))); (data, ext) = (Data(p.utf8), "html") }
            else if let b = (r["pdf"] as? String).flatMap({ Data(base64Encoded: $0) }) { content = .pdf(b); (data, ext) = (b, "pdf") }
            else { let t = r["text"] as? String ?? ""; content = .words(t); (data, ext) = (Data(t.utf8), "md") }
            let name = art.title.map { $0.isLetter || $0.isNumber || " -_".contains($0) ? $0 : "-" }.prefix(60)
            let u = URL.temporaryDirectory.appending(path: String(name) + "." + ext)
            try data.write(to: u, options: .completeFileProtection)
            file = u
        } catch { if content == nil { failed = error.localizedDescription } }
    }
}

/// An agent's page, which is untrusted: the same layers as on the Mac (ADR 0016). Its own policy allows no
/// network, a rule list blocks every address, only the one load made here is allowed, nothing is stored,
/// no script can reach the app, peer connections are off in the engine and gone from every frame,
/// and no link takes a click.
struct Untrusted: UIViewRepresentable {
    let html: String?, pdf: Data?
    private static let rules = #"[{"trigger":{"url-filter":"^[a-zA-Z][a-zA-Z0-9+.-]*://"},"action":{"type":"block"}}]"#
    /// The Mac's own script (talaria-ui/assets/web/guard.js, copied in by build.sh).
    private static let first = Bundle.main.url(forResource: "guard", withExtension: "js").flatMap { try? String(contentsOf: $0, encoding: .utf8) }
    final class Guard: NSObject, WKNavigationDelegate {
        var left = 0
        var shown: Int?
        var view: WKWebView?
        var wanted: (() -> Void)?
        func webView(_ w: WKWebView, decidePolicyFor a: WKNavigationAction, preferences p: WKWebpagePreferences, decisionHandler d: @escaping (WKNavigationActionPolicy, WKWebpagePreferences) -> Void) {
            p.isLockdownModeEnabled = true
            let ok = left > 0 && a.targetFrame?.isMainFrame == true
            if ok { left -= 1 }
            d(ok ? .allow : .cancel, p)
        }
    }
    func makeCoordinator() -> Guard { Guard() }
    func makeUIView(context: Context) -> UIView {
        let box = UIView(), g = context.coordinator
        WKContentRuleListStore.default().compileContentRuleList(forIdentifier: "talaria-no-network", encodedContentRuleList: Self.rules) { list, _ in
            // Without the rules and the script nothing is loaded.
            guard let list, let first = Self.first else { return }
            let c = WKWebViewConfiguration()
            c.websiteDataStore = .nonPersistent()
            c.userContentController.add(list)
            c.userContentController.addUserScript(WKUserScript(source: first, injectionTime: .atDocumentStart, forMainFrameOnly: false))
            c.preferences.javaScriptCanOpenWindowsAutomatically = false
            c.defaultWebpagePreferences.isLockdownModeEnabled = true
            c.dataDetectorTypes = []
            let w = WKWebView(frame: box.bounds, configuration: c)
            w.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            w.navigationDelegate = g
            w.allowsLinkPreview = false
            box.addSubview(w)
            g.view = w
            g.wanted?()
        }
        return box
    }
    func updateUIView(_ v: UIView, context: Context) {
        let g = context.coordinator, key = (html?.hashValue ?? 0) ^ (pdf?.hashValue ?? 0)
        g.wanted = { [weak g] in
            guard let g, let w = g.view, g.shown != key else { return }
            (g.shown, g.left) = (key, 1)
            let blank = URL(string: "about:blank")!
            if let html { w.loadHTMLString(html, baseURL: blank) } else if let pdf { w.load(pdf, mimeType: "application/pdf", characterEncodingName: "", baseURL: blank) }
        }
        g.wanted?()
    }
}
