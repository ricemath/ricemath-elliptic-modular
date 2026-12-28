import Foundation
import XCTest

final class CoverageTests: XCTestCase {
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

    func omitted() throws -> [String: String] {
        let url = repoRoot().appendingPathComponent("swift/not-in-this-package.tsv")
        var table: [String: String] = [:]
        for line in try readText(url).split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv needs a reason: \(line)")
            if cells.count == 2 { table[cells[0]] = cells[1] }
        }
        return table
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let wrapper = try swiftText(
            under: repoRoot().appendingPathComponent("swift/Sources/RiceMathEllipticModular"))
        let reasons = try omitted()
        var missing: [String] = []
        for name in names where !wrapper.contains("rm_elliptic_\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(
            missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing)")
        for name in reasons.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names a function that is not in the headers: \(name)")
        }
        for name in reasons.keys where wrapper.contains("rm_elliptic_\(name)(") {
            XCTFail("\(name) has a Swift call and a line in not-in-this-package.tsv")
        }
    }
}
