import CRiceMathEllipticModular

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case unsupported = 2
    case noValue = 3
    case noConvergence = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7
    case badStdDev = 8
    case badCorrelation = 9
    case unavailable = 10
}

/// The error that a call throws when the library rejects the input.
public struct EllipticError: Error, Sendable, CustomStringConvertible {
    /// The status code of the C call.
    public let code: Int32
    /// The kind of the error.
    public let kind: ErrorKind
    /// The zero-based position of the argument, or nil when no argument is meant.
    public let position: Int?
    /// The name of the input, or an empty text.
    public let field: String
    /// The reason, in words.
    public let reason: String
    /// The expected count, when the library gives it.
    public let expected: UInt64?
    /// The found count, when the library gives it.
    public let found: UInt64?
    /// The index, when the library gives it.
    public let index: UInt64?
    /// The expected value, when the library gives it.
    public let expectedValue: Double?
    /// The found value, when the library gives it.
    public let foundValue: Double?

    public var description: String {
        let place = field.isEmpty ? "" : " \(field)"
        return "\(kind)\(place): \(reason)"
    }

    init(
        kind: ErrorKind, field: String, reason: String, code: Int32 = 0, position: Int? = nil
    ) {
        self.code = code
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    init(code: Int32, detail: rm_elliptic_error_detail) {
        var d = detail
        let raw = rm_elliptic_error_kind(code)
        self.code = code
        kind = ErrorKind(rawValue: raw) ?? .unknownError
        position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        field = withUnsafeBytes(of: &d.field) { text($0) }
        reason = withUnsafeBytes(of: &d.reason) { text($0) }
        expected = d.set & 1 != 0 ? d.expected : nil
        found = d.set & 2 != 0 ? d.found : nil
        index = d.set & 4 != 0 ? d.index : nil
        expectedValue = d.set & 8 != 0 ? d.expected_value : nil
        foundValue = d.set & 16 != 0 ? d.found_value : nil
    }
}

private func text(_ bytes: UnsafeRawBufferPointer) -> String {
    let chars = bytes.prefix { $0 != 0 }
    return String(decoding: chars, as: UTF8.self)
}

func checkCode(_ code: Int32, _ detail: rm_elliptic_error_detail) throws {
    if code != 0 {
        throw EllipticError(code: code, detail: detail)
    }
}

/// The largest |q| that the theta functions accept.
public func thetaQMax() -> Double { rm_elliptic_theta_q_max() }

/// The largest number of steps of `reduceTau`.
public func reduceMaxSteps() -> Int { Int(rm_elliptic_reduce_max_steps()) }

/// The kind number of a status code; 0 for success.
public func errorKind(code: Int32) -> Int32 { rm_elliptic_error_kind(code) }

/// The name of the kind of a status code.
public func errorKindName(code: Int32) -> String {
    String(cString: rm_elliptic_error_kind_name(code))
}

/// The version of the C library.
public func version() -> String { String(cString: rm_elliptic_version()) }

/// The text of a note of an uncertain result.
public func noteText(note: Int32) -> String { String(cString: rm_elliptic_note_text(note)) }

/// The length of the work buffer that a point count needs for the prime `p`.
public func curvePointCountWorkLen(p: UInt64) -> Int {
    Int(rm_elliptic_curve_point_count_work_len(p))
}

/// Tell whether `n` is prime.
public func curveIsPrime(n: UInt64) -> Bool { rm_elliptic_curve_is_prime(n) != 0 }

/// The result of a call with arrays.
public struct Propagated: Sendable, Equatable {
    /// The values of the outputs.
    public let values: [Double]
    /// The standard deviations of the outputs.
    public let stdDevs: [Double]
    /// The note of each output; see `noteText`.
    public let notes: [Int32]
    /// The gradient (outputs by inputs, row-major), when it was asked for.
    public let gradient: [Double]?
}

typealias PropagateFunction = (
    UnsafePointer<Double>?, UnsafePointer<Double>?, UnsafePointer<Double>?,
    UnsafeMutablePointer<Double>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<Int32>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<rm_elliptic_error_detail>?
) -> Int32

func propagateCall(
    outputs: Int, values: [Double], stdDevs: [Double], correlation: [Double]?,
    wantGradient: Bool, call: PropagateFunction
) throws -> Propagated {
    let n = values.count
    if stdDevs.count != n {
        throw EllipticError(
            kind: .invalidInput, field: "std_dev", reason: "one standard deviation for each value")
    }
    if let c = correlation, c.count != n * n {
        throw EllipticError(
            kind: .badCorrelation, field: "corr", reason: "the matrix has n times n entries")
    }
    var outValues = [Double](repeating: 0, count: outputs)
    var outDevs = [Double](repeating: 0, count: outputs)
    var outNotes = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: wantGradient ? outputs * n : 1)
    var detail = rm_elliptic_error_detail()
    let corr = correlation ?? []
    let code = values.withUnsafeBufferPointer { v in
        stdDevs.withUnsafeBufferPointer { s in
            corr.withUnsafeBufferPointer { c in
                call(
                    v.baseAddress, s.baseAddress, correlation == nil ? nil : c.baseAddress,
                    &outValues, &outDevs, &outNotes, wantGradient ? &grad : nil, &detail)
            }
        }
    }
    try checkCode(code, detail)
    return Propagated(
        values: outValues, stdDevs: outDevs, notes: outNotes, gradient: wantGradient ? grad : nil)
}
