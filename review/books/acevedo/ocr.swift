import Foundation
import Vision
import AppKit
// usage: ocr <image.png>  -> prints text \t x \t y \t w \t h (normalized, origin bottom-left)
let path = CommandLine.arguments[1]
guard let img = NSImage(contentsOfFile: path), let cg = img.cgImage(forProposedRect: nil, context: nil, hints: nil) else { print("FAIL"); exit(1) }
let req = VNRecognizeTextRequest()
req.recognitionLevel = .accurate
req.usesLanguageCorrection = false
req.minimumTextHeight = 0.01
let h = VNImageRequestHandler(cgImage: cg, options: [:])
try h.perform([req])
for o in req.results ?? [] {
  guard let t = o.topCandidates(1).first else { continue }
  let b = o.boundingBox
  print("\(t.string)\t\(b.origin.x)\t\(b.origin.y)\t\(b.size.width)\t\(b.size.height)")
}
