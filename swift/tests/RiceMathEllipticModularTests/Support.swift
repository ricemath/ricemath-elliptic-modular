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
