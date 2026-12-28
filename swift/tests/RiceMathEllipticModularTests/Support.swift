import Foundation

/// The root folder of the repository, found from the path of this file.
func repoRoot() -> URL {
    URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()
}

/// Read a text file; a missing file is a failure of the test, never a skip.
func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// All text of the Swift files under a folder.
func swiftText(under folder: URL) throws -> String {
    var all = ""
    let names = try FileManager.default.contentsOfDirectory(atPath: folder.path).sorted()
    for name in names where name.hasSuffix(".swift") {
        all += try readText(folder.appendingPathComponent(name))
    }
    return all
}

/// The function names of the C headers, without the prefix `rm_elliptic_`.
func headerFunctions() throws -> [String] {
    let include = repoRoot().appendingPathComponent("capi/include")
    var names: [String] = []
    let pattern = try NSRegularExpression(
        pattern: #"^[a-z_0-9 ]+?[ *]rm_elliptic_(\w+)\("#, options: [.anchorsMatchLines])
    for file in ["ricemath_elliptic.h", "ricemath_elliptic_uncertain.h"] {
        let text = try readText(include.appendingPathComponent(file))
        let range = NSRange(text.startIndex..., in: text)
        for m in pattern.matches(in: text, range: range) {
            if let r = Range(m.range(at: 1), in: text), !text[..<r.lowerBound].hasSuffix("typedef ") {
                names.append(String(text[r]))
            }
        }
    }
    return Array(Set(names)).sorted()
}
