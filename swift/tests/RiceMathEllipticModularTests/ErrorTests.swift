import RiceMathEllipticModular
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try ellipk(m: 2.0)) { error in
            guard let e = error as? EllipticError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "m")
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testPositionOfSecondArgument() {
        XCTAssertThrowsError(try jacobiSn(u: 0.5, m: 3.0)) { error in
            let e = error as? EllipticError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.position, 1)
            XCTAssertEqual(e?.field, "m")
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try ellipk(m: Float(2.0))) { error in
            XCTAssertEqual((error as? EllipticError)?.kind, .invalidInput)
        }
    }

    func testBadStandardDeviation() {
        XCTAssertThrowsError(try ellipk(m: Measured(value: 0.5, stdDev: -1.0))) { error in
            let e = error as? EllipticError
            XCTAssertEqual(e?.kind, .badStdDev)
            XCTAssertEqual(e?.field, "std_dev")
        }
    }

    func testBadArrayLengthThrows() {
        XCTAssertThrowsError(try ellipkPropagate(values: [0.5], stdDevs: [])) { error in
            XCTAssertEqual((error as? EllipticError)?.kind, .invalidInput)
        }
    }

    func testSuccessAndHelpers() throws {
        XCTAssertEqual(try ellipk(m: 0.5), 1.8540746773013717, accuracy: 1e-15)
        XCTAssertEqual(errorKind(code: 0), 0)
        XCTAssertEqual(errorKindName(code: 1 + 256), "invalid_input")
        XCTAssertFalse(version().isEmpty)
        XCTAssertTrue(thetaQMax() > 0 && thetaQMax() < 1)
        XCTAssertTrue(reduceMaxSteps() > 0)
        XCTAssertTrue(curveIsPrime(n: 101))
        XCTAssertFalse(curveIsPrime(n: 100))
    }

    func testMeasuredResultAndNote() throws {
        let k = try ellipk(m: Measured(value: 0.5, stdDev: 0.01))
        XCTAssertEqual(k.value, 1.8540746773013717, accuracy: 1e-15)
        XCTAssertEqual(k.stdDev, 0.00847213084793979, accuracy: 1e-12)
        XCTAssertEqual(k.note, 0)
        let edge = try ellipk(m: Measured(value: 0.999999999999, stdDev: 1e-6))
        XCTAssertNotEqual(edge.note, 0)
        XCTAssertFalse(noteText(note: edge.note).isEmpty)
    }

    func testPropagateAndCurveCalls() throws {
        let r = try ellipkPropagate(values: [0.5], stdDevs: [0.01], wantGradient: true)
        XCTAssertEqual(r.values[0], 1.8540746773013717, accuracy: 1e-15)
        XCTAssertEqual(r.gradient?.count, 1)
        let n = try curvePointCount(a: 2, b: 3, p: 97)
        XCTAssertEqual(try curvePointCountBsgs(a: 2, b: 3, p: 97), n)
        XCTAssertEqual(try curvePointCountLegendre(a: 2, b: 3, p: 97), n)
        XCTAssertThrowsError(try curvePointCount(a: 2, b: 3, p: 100))
    }
}
