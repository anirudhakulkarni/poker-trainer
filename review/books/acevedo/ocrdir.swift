import Foundation
import Vision
import AppKit
let dir = CommandLine.arguments[1]
let fm = FileManager.default
let files = (try? fm.contentsOfDirectory(atPath: dir))?.filter{ $0.hasSuffix(".png") }.sorted() ?? []
for f in files {
  guard let img = NSImage(contentsOfFile: dir + "/" + f), let cg = img.cgImage(forProposedRect: nil, context: nil, hints: nil) else { continue }
  let req = VNRecognizeTextRequest()
  req.recognitionLevel = .accurate
  req.usesLanguageCorrection = false
  req.customWords = ["1","2","3","4","5","6","7","8","9"]
  let h = VNImageRequestHandler(cgImage: cg, options: [:])
  try? h.perform([req])
  let s = (req.results ?? []).compactMap{ $0.topCandidates(1).first?.string }.joined(separator: " ")
  print("\(f)\t\(s)")
}
