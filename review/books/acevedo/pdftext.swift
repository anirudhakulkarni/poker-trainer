import Foundation
import PDFKit
// usage: pdftext <in.pdf> <out.txt> [--info]
let a = CommandLine.arguments
guard a.count >= 3, let doc = PDFDocument(url: URL(fileURLWithPath: a[1])) else { print("FAIL"); exit(1) }
if a.count > 3 && a[3] == "--info" {
    let at = doc.documentAttributes ?? [:]
    let t = (at[PDFDocumentAttribute.titleAttribute] as? String) ?? ""
    let au = (at[PDFDocumentAttribute.authorAttribute] as? String) ?? ""
    var first = ""
    for i in 0..<min(doc.pageCount, 4) { first += (doc.page(at: i)?.string ?? "") + " " }
    first = first.replacingOccurrences(of: "\n", with: " ").replacingOccurrences(of: "  ", with: " ")
    print("\(doc.pageCount)\t\(t)\t\(au)\t\(String(first.prefix(220)))")
    exit(0)
}
var out = ""
for i in 0..<doc.pageCount { out += "\n\n[[page \(i+1)]]\n" + (doc.page(at: i)?.string ?? "") }
try? out.write(toFile: a[2], atomically: true, encoding: .utf8)
print("\(doc.pageCount) pages, \(out.count) chars")
