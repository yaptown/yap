import SwiftUI
import WebKit

private extension WKWebView {
    /// Drawings are SVGs that move with CSS, so WebKit draws them.
    static func forDrawings(size: CGSize = .zero) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.defaultWebpagePreferences.allowsContentJavaScript = false
        let web = WKWebView(frame: CGRect(origin: .zero, size: size), configuration: configuration)
        web.isOpaque = false
        web.backgroundColor = .clear
        web.scrollView.backgroundColor = .clear
        web.scrollView.contentInsetAdjustmentBehavior = .never
        return web
    }
    func load(drawing svg: String) {
        loadHTMLString("""
            <meta name="viewport" content="width=device-width"><style>body{margin:0;background:transparent}svg{display:block;width:100vw}</style>\(svg)
            """, baseURL: nil)
    }
}

/// An animated drawing. WebKit stills it under Reduce Motion. Its space is tinted until it loads.
/// Each one runs a process of its own, so a screen of many wants `DrawingStills`.
final class DrawingView: UIView, WKNavigationDelegate {
    private let web = WKWebView.forDrawings()
    init(tint: UIColor) {
        super.init(frame: .zero)
        // Taps belong to what the drawing is on.
        isUserInteractionEnabled = false
        backgroundColor = tint
        web.alpha = 0
        web.navigationDelegate = self
        web.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(web)
    }
    required init?(coder: NSCoder) { fatalError() }
    func show(_ svg: String) { web.load(drawing: svg) }
    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        web.alpha = 1
        backgroundColor = .clear
    }
}

struct Drawing: UIViewRepresentable {
    let svg: String
    func makeUIView(context: Context) -> DrawingView {
        let view = DrawingView(tint: UIColor(Color.yapText.opacity(0.05)))
        view.show(svg)
        return view
    }
    func updateUIView(_ view: DrawingView, context: Context) {}
}

/// Draws 8:5 drawings as images, one after another in a single web view.
@MainActor final class DrawingStills: NSObject, WKNavigationDelegate {
    private lazy var web: WKWebView = {
        let web = WKWebView.forDrawings(size: CGSize(width: 320, height: 200))
        web.navigationDelegate = self
        return web
    }()
    private var last: Task<UIImage?, Never>?
    private var loading: CheckedContinuation<Void, Never>?

    func image(_ svg: String) async -> UIImage? {
        let task = Task { [last] in
            _ = await last?.value
            await withCheckedContinuation {
                loading = $0
                // The style only holds the animation.
                web.load(drawing: svg.replacing(/<style>.*?<\/style>/.dotMatchesNewlines(), with: ""))
            }
            let snapshot = WKSnapshotConfiguration()
            snapshot.snapshotWidth = 200
            return try? await web.takeSnapshot(configuration: snapshot)
        }
        last = task
        return await task.value
    }
    private func loaded() {
        loading?.resume()
        loading = nil
    }
    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) { loaded() }
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) { loaded() }
}
