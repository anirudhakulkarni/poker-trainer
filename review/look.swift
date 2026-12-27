// Shows the app exactly as the Mac app does (same WebKit view, dark or light, same window size) without putting a window on screen.
// Reads one command per line on stdin and answers with one line of JSON:
//   js <code>      runs code in the page, returns its value (promises are awaited)
//   shot <path>    saves what's on screen as a PNG
//   open <url>     loads a page
import AppKit
import WebKit

let args = CommandLine.arguments
let width = args.count > 1 ? Double(args[1])! : 1080
let height = args.count > 2 ? Double(args[2])! : 1100
let dark = args.count > 3 ? args[3] == "dark" : true

func answer(_ ok: Bool, _ v: Any?) {
    let o: [String: Any] = ["ok": ok, "value": v ?? NSNull()]
    let d = (try? JSONSerialization.data(withJSONObject: o, options: [.fragmentsAllowed])) ?? "{\"ok\":false,\"value\":\"not serialisable\"}".data(using: .utf8)!
    FileHandle.standardOutput.write(d + "\n".data(using: .utf8)!)
}

final class Look: NSObject, WKNavigationDelegate {
    let web: WKWebView
    let win: NSWindow
    var loading = false
    override init() {
        web = WKWebView(frame: NSRect(x: 0, y: 0, width: width, height: height), configuration: WKWebViewConfiguration())
        win = NSWindow(contentRect: NSRect(x: -20000, y: -20000, width: width, height: height), styleMask: [.borderless], backing: .buffered, defer: false)
        super.init()
        let look = NSAppearance(named: dark ? .darkAqua : .aqua)
        NSApp.appearance = look; win.appearance = look; web.appearance = look
        win.contentView = web; web.navigationDelegate = self; win.orderBack(nil)
    }
    func webView(_ w: WKWebView, didFinish n: WKNavigation!) { if loading { loading = false; answer(true, "loaded") } }
    func webView(_ w: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError e: Error) { if loading { loading = false; answer(false, e.localizedDescription) } }
    func run(_ line: String) {
        let parts = line.split(separator: " ", maxSplits: 1).map(String.init)
        let arg = parts.count > 1 ? parts[1] : ""
        switch parts.first ?? "" {
        case "open":
            loading = true; web.load(URLRequest(url: URL(string: arg)!))
        case "js":
            web.callAsyncJavaScript("return await (0,eval)(code)", arguments: ["code": arg], in: nil, in: .page) { r in
                switch r { case .success(let v): answer(true, v); case .failure(let e): answer(false, (e as NSError).userInfo["WKJavaScriptExceptionMessage"] ?? e.localizedDescription) }
            }
        case "shot":
            let c = WKSnapshotConfiguration(); c.afterScreenUpdates = true
            web.takeSnapshot(with: c) { img, e in
                guard let img = img, let t = img.tiffRepresentation, let b = NSBitmapImageRep(data: t), let p = b.representation(using: .png, properties: [:]) else { answer(false, e?.localizedDescription ?? "no picture"); return }
                do { try p.write(to: URL(fileURLWithPath: arg)); answer(true, "\(b.pixelsWide)x\(b.pixelsHigh)") } catch { answer(false, error.localizedDescription) }
            }
        default: answer(false, "unknown command")
        }
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let look = Look()
Thread.detachNewThread {
    while let line = readLine() { DispatchQueue.main.async { look.run(line) } }
    DispatchQueue.main.async { NSApp.terminate(nil) }
}
app.run()
