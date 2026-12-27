import Cocoa
let s = 1024.0, i = NSImage(size: NSSize(width: s, height: s)); i.lockFocus()
NSColor(red: 0.12, green: 0.42, blue: 0.31, alpha: 1).setFill(); NSBezierPath(roundedRect: NSRect(x: 90, y: 90, width: 844, height: 844), xRadius: 190, yRadius: 190).fill()
let p = NSMutableParagraphStyle(); p.alignment = .center
("♠" as NSString).draw(in: NSRect(x: 0, y: 120, width: s, height: 800), withAttributes: [.font: NSFont.systemFont(ofSize: 640), .foregroundColor: NSColor.white, .paragraphStyle: p]); i.unlockFocus()
try! NSBitmapImageRep(data: i.tiffRepresentation!)!.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
