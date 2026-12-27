import Foundation
import PDFKit
import AppKit
// usage: render <in.pdf> <outdir> <scale> <page1> [page2 ...]   (1-based pages)
let a = CommandLine.arguments
guard a.count >= 5, let doc = PDFDocument(url: URL(fileURLWithPath: a[1])) else { print("FAIL"); exit(1) }
let outdir = a[2]; let scale = CGFloat(Double(a[3]) ?? 2.0)
for ps in a[4...] {
  guard let n = Int(ps), let page = doc.page(at: n-1) else { continue }
  let r = page.bounds(for: .mediaBox)
  let w = Int(r.width*scale), h = Int(r.height*scale)
  let cs = CGColorSpaceCreateDeviceRGB()
  guard let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { continue }
  ctx.setFillColor(CGColor(red:1,green:1,blue:1,alpha:1)); ctx.fill(CGRect(x:0,y:0,width:w,height:h))
  ctx.scaleBy(x: scale, y: scale)
  ctx.translateBy(x: -r.origin.x, y: -r.origin.y)
  page.draw(with: .mediaBox, to: ctx)
  guard let img = ctx.makeImage() else { continue }
  let rep = NSBitmapImageRep(cgImage: img)
  let data = rep.representation(using: .png, properties: [:])!
  try? data.write(to: URL(fileURLWithPath: "\(outdir)/p\(n).png"))
}
print("done")
