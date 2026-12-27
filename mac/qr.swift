// qr.swift <text> <out.png>: a big QR code with a white border
import AppKit
import CoreImage
let a = CommandLine.arguments, f = CIFilter(name: "CIQRCodeGenerator")!; f.setValue(a[1].data(using: .utf8), forKey: "inputMessage"); f.setValue("M", forKey: "inputCorrectionLevel")
let q = f.outputImage!, s = 720 / q.extent.width, g = CIContext().createCGImage(q.transformed(by: CGAffineTransform(scaleX: s, y: s)).samplingNearest(), from: CGRect(x: 0, y: 0, width: 720, height: 720))!
let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 840, pixelsHigh: 840, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: r); NSColor.white.setFill(); NSRect(x: 0, y: 0, width: 840, height: 840).fill(); NSGraphicsContext.current!.cgContext.draw(g, in: CGRect(x: 60, y: 60, width: 720, height: 720)); NSGraphicsContext.current!.flushGraphics()
try! r.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[2]))
