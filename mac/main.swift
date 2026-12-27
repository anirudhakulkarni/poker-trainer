// A small native window around the local trainer. Nothing here talks to the internet.
import Cocoa
import WebKit
class App: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    var win: NSWindow!, web: WKWebView!, eng: Process?, tries = 0
    let url = URL(string: "http://127.0.0.1:7788/")!
    func applicationDidFinishLaunching(_ n: Notification) {
        let p = Process(); p.executableURL = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/poker-trainer")
        p.environment = ProcessInfo.processInfo.environment.merging(["POKER_CHILD": "1"]) { _, b in b }; p.standardOutput = FileHandle.nullDevice; p.standardError = FileHandle.nullDevice; try? p.run(); eng = p
        win = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1400, height: 880), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        win.title = "Poker Trainer"; win.minSize = NSSize(width: 1080, height: 680); win.setFrameAutosaveName("main"); if win.frame.origin == .zero { win.center() }
        web = WKWebView(frame: .zero, configuration: WKWebViewConfiguration()); web.navigationDelegate = self; win.contentView = web; win.makeKeyAndOrderFront(nil); win.makeFirstResponder(web)
        NSApp.activate(ignoringOtherApps: true); load()
    }
    func load() { web.load(URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData)) }
    func webView(_ w: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError e: Error) { tries += 1; if tries < 60 { DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { self.load() } } }
    func webView(_ w: WKWebView, decidePolicyFor a: WKNavigationAction, decisionHandler d: @escaping (WKNavigationActionPolicy) -> Void) { d(a.request.url?.host == "127.0.0.1" ? .allow : .cancel) }
    func applicationShouldTerminateAfterLastWindowClosed(_ s: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ n: Notification) { eng?.terminate() }
}
let app = NSApplication.shared, d = App(); app.delegate = d; app.setActivationPolicy(.regular)
let bar = NSMenu(), a = NSMenuItem(), e = NSMenuItem(), w = NSMenuItem(); [a, e, w].forEach { bar.addItem($0) }
let am = NSMenu(); am.addItem(withTitle: "Hide Poker Trainer", action: #selector(NSApplication.hide(_:)), keyEquivalent: "h"); am.addItem(withTitle: "Quit Poker Trainer", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"); a.submenu = am
let em = NSMenu(title: "Edit"); em.addItem(withTitle: "Copy", action: #selector(NSText.copy(_:)), keyEquivalent: "c"); em.addItem(withTitle: "Paste", action: #selector(NSText.paste(_:)), keyEquivalent: "v"); em.addItem(withTitle: "Select All", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a"); e.submenu = em
let wm = NSMenu(title: "Window"); wm.addItem(withTitle: "Close", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w"); wm.addItem(withTitle: "Minimize", action: #selector(NSWindow.performMiniaturize(_:)), keyEquivalent: "m"); w.submenu = wm
app.mainMenu = bar; app.run()
