import RiceMathEllipticModular
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() async throws {
        let expected = try ellipk(m: 0.3)
        let results = try await withThrowingTaskGroup(of: [Double].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    try (0..<2000).map { _ in try ellipk(m: 0.3) }
                }
            }
            var all: [Double] = []
            for try await part in group { all += part }
            return all
        }
        XCTAssertEqual(results.count, 8000)
        XCTAssertTrue(results.allSatisfy { $0 == expected })
    }

    func testFourThreadsGetTheirOwnErrors() async throws {
        let kinds = try await withThrowingTaskGroup(of: ErrorKind?.self) { group in
            for i in 0..<4 {
                group.addTask {
                    do {
                        _ = try ellipk(m: 1.5 + Double(i))
                        return nil
                    } catch let e as EllipticError {
                        return e.kind
                    }
                }
            }
            var all: [ErrorKind?] = []
            for try await k in group { all.append(k) }
            return all
        }
        XCTAssertEqual(kinds.count, 4)
        XCTAssertTrue(kinds.allSatisfy { $0 == .invalidInput })
    }
}
