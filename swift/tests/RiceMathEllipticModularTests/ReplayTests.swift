import Foundation
import RiceMathEllipticModular
import XCTest

enum ReplayError: Error { case unknownFunction(String) }

/// Replays the tables that the Java replay reads, with the same tolerances.
final class ReplayTests: XCTestCase {
    static let replayed: Set<String> = [
        "ellipk", "ellipe", "nome", "parameter_from_nome", "jacobi_sn", "jacobi_cn",
        "jacobi_dn", "jacobi_am", "jacobi_sn_complex", "jacobi_cn_complex",
        "jacobi_dn_complex", "theta1", "theta2", "theta3", "theta4", "dedekind_eta",
        "eisenstein_e4", "eisenstein_e6", "modular_discriminant", "klein_j", "reduce_tau",
        "automorphy_factor",
    ]

    func number(_ s: String) -> Double {
        switch s.lowercased() {
        case "nan": return Double.nan
        case "inf": return Double.infinity
        case "-inf": return -Double.infinity
        default: return Double(s) ?? Double.nan
        }
    }

    func optional(_ s: String) -> Double { s == "-" ? 0.0 : number(s) }

    func rows(_ name: String) throws -> [[String]] {
        let url = repoRoot().appendingPathComponent("tests/fixtures/\(name)")
        var out: [[String]] = []
        var header = true
        for line in try readText(url).components(separatedBy: "\n") {
            if line.isEmpty || line.hasPrefix("#") { continue }
            if header { header = false; continue }
            out.append(line.components(separatedBy: "\t"))
        }
        return out
    }

    func call64(_ f: String, _ a: Double, _ ai: Double, _ b: Double, _ bi: Double) throws
        -> (Double, Double)
    {
        let z = Complex(re: a, im: ai)
        let q = Complex(re: b, im: bi)
        func parts(_ c: Complex) -> (Double, Double) { (c.re, c.im) }
        switch f {
        case "ellipk": return (try ellipk(m: a), 0)
        case "ellipe": return (try ellipe(m: a), 0)
        case "nome": return (try nome(m: a), 0)
        case "parameter_from_nome": return (try parameterFromNome(q: a), 0)
        case "jacobi_sn": return (try jacobiSn(u: a, m: b), 0)
        case "jacobi_cn": return (try jacobiCn(u: a, m: b), 0)
        case "jacobi_dn": return (try jacobiDn(u: a, m: b), 0)
        case "jacobi_am": return (try jacobiAm(u: a, m: b), 0)
        case "jacobi_sn_complex": return parts(try jacobiSnComplex(z: z, m: b))
        case "jacobi_cn_complex": return parts(try jacobiCnComplex(z: z, m: b))
        case "jacobi_dn_complex": return parts(try jacobiDnComplex(z: z, m: b))
        case "theta1": return parts(try theta1(z: z, q: q))
        case "theta2": return parts(try theta2(z: z, q: q))
        case "theta3": return parts(try theta3(z: z, q: q))
        case "theta4": return parts(try theta4(z: z, q: q))
        case "dedekind_eta": return parts(try dedekindEta(tau: z))
        case "eisenstein_e4": return parts(try eisensteinE4(tau: z))
        case "eisenstein_e6": return parts(try eisensteinE6(tau: z))
        case "modular_discriminant": return parts(try modularDiscriminant(tau: z))
        case "klein_j": return parts(try kleinJ(tau: z))
        default: throw ReplayError.unknownFunction(f)
        }
    }

    func call32(_ f: String, _ a: Double, _ ai: Double, _ b: Double, _ bi: Double) throws
        -> (Double, Double)
    {
        let fa = Float(a)
        let fb = Float(b)
        let z = ComplexF32(re: fa, im: Float(ai))
        let q = ComplexF32(re: fb, im: Float(bi))
        func parts(_ c: ComplexF32) -> (Double, Double) { (Double(c.re), Double(c.im)) }
        switch f {
        case "ellipk": return (Double(try ellipk(m: fa)), 0)
        case "ellipe": return (Double(try ellipe(m: fa)), 0)
        case "nome": return (Double(try nome(m: fa)), 0)
        case "parameter_from_nome": return (Double(try parameterFromNome(q: fa)), 0)
        case "jacobi_sn": return (Double(try jacobiSn(u: fa, m: fb)), 0)
        case "jacobi_cn": return (Double(try jacobiCn(u: fa, m: fb)), 0)
        case "jacobi_dn": return (Double(try jacobiDn(u: fa, m: fb)), 0)
        case "jacobi_am": return (Double(try jacobiAm(u: fa, m: fb)), 0)
        case "jacobi_sn_complex": return parts(try jacobiSnComplex(z: z, m: fb))
        case "jacobi_cn_complex": return parts(try jacobiCnComplex(z: z, m: fb))
        case "jacobi_dn_complex": return parts(try jacobiDnComplex(z: z, m: fb))
        case "theta1": return parts(try theta1(z: z, q: q))
        case "theta2": return parts(try theta2(z: z, q: q))
        case "theta3": return parts(try theta3(z: z, q: q))
        case "theta4": return parts(try theta4(z: z, q: q))
        case "dedekind_eta": return parts(try dedekindEta(tau: z))
        case "eisenstein_e4": return parts(try eisensteinE4(tau: z))
        case "eisenstein_e6": return parts(try eisensteinE6(tau: z))
        case "modular_discriminant": return parts(try modularDiscriminant(tau: z))
        case "klein_j": return parts(try kleinJ(tau: z))
        default: throw ReplayError.unknownFunction(f)
        }
    }

    func errorMatches(_ e: EllipticError, _ expected: String) -> Bool {
        let p = expected.split(separator: ":", maxSplits: 1).map(String.init)
        let kind: ErrorKind
        switch p[0] {
        case "NoValue": kind = .noValue
        case "InvalidInput": kind = .invalidInput
        case "Unsupported": kind = .unsupported
        default: return false
        }
        return e.kind == kind && (p.count < 2 || p[1] == e.field)
    }

    func values(_ file: String, single: Bool) throws -> Int {
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var failures: [String] = []
        let table = try rows(file)
        for r in table {
            let (f, err) = (r[0], r[10])
            let (a, ai, b, bi) = (optional(r[1]), optional(r[2]), optional(r[3]), optional(r[4]))
            do {
                let y = single ? try call32(f, a, ai, b, bi) : try call64(f, a, ai, b, bi)
                if err != "-" {
                    failures.append("\(file): \(r) should fail with \(err)")
                    continue
                }
                let dist = hypot(y.0 - number(r[5]), y.1 - optional(r[6]))
                if !(dist <= number(r[8]) * eps * number(r[7])) {
                    failures.append("\(file): \(r) got \(y)")
                }
            } catch let e as EllipticError {
                if err == "-" || !errorMatches(e, err) {
                    failures.append("\(file): \(r) threw \(e)")
                }
            }
        }
        XCTAssertTrue(failures.isEmpty, failures.prefix(20).joined(separator: "\n"))
        return table.count
    }

    func reductions(_ file: String, single: Bool) throws -> Int {
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var failures: [String] = []
        let table = try rows(file)
        for r in table {
            let (tre, tim) = (number(r[0]), number(r[1]))
            do {
                var t = (0.0, 0.0)
                var m: [Int64] = []
                var root = 0
                if single {
                    let x = try reduceTau(tau: ComplexF32(re: Float(tre), im: Float(tim)))
                    t = (Double(x.tau.re), Double(x.tau.im))
                    (m, root) = ([x.a, x.b, x.c, x.d], Int(x.etaRoot))
                    let f = try automorphyFactor(r: x, tau: ComplexF32(re: Float(tre), im: Float(tim)))
                    if f.re.isNaN { failures.append("\(file): \(r) automorphy factor is NaN") }
                } else {
                    let x = try reduceTau(tau: Complex(re: tre, im: tim))
                    t = (x.tau.re, x.tau.im)
                    (m, root) = ([x.a, x.b, x.c, x.d], Int(x.etaRoot))
                    let f = try automorphyFactor(r: x, tau: Complex(re: tre, im: tim))
                    let c = Double(x.c)
                    let off = hypot(f.re - (c * tre + Double(x.d)), f.im - c * tim)
                    if off > 1e-9 * (1 + abs(c * tre)) {
                        failures.append("\(file): \(r) automorphy factor \(f)")
                    }
                }
                if r[12] != "-" {
                    failures.append("\(file): \(r) should fail with \(r[12])")
                    continue
                }
                let dist = hypot(t.0 - number(r[2]), t.1 - number(r[3]))
                if !(dist <= number(r[10]) * eps * number(r[9])) {
                    failures.append("\(file): \(r) got \(t)")
                }
                if m[0] * m[3] - m[1] * m[2] != 1 { failures.append("\(file): \(r) determinant") }
                if r[11] == "1" {
                    let want = [r[4], r[5], r[6], r[7]].map { Int64($0) ?? 0 }
                    if m != want || root != Int(r[8]) { failures.append("\(file): \(r) matrix") }
                }
            } catch let e as EllipticError {
                if r[12] == "-" { failures.append("\(file): \(r) threw \(e)") }
            }
        }
        XCTAssertTrue(failures.isEmpty, failures.prefix(20).joined(separator: "\n"))
        return table.count
    }

    func testReplayOfTheFixtureTables() throws {
        var n = try values("values.tsv", single: false)
        n += try values("values_f32.tsv", single: true)
        n += try reductions("reduce.tsv", single: false)
        n += try reductions("reduce_f32.tsv", single: true)
        XCTAssertGreaterThanOrEqual(n, 1000, "too few rows replayed")
        print("replayed rows: \(n)")
        var without: [String] = []
        for name in try headerFunctions() {
            let base = name.replacingOccurrences(of: "_f32", with: "")
                .replacingOccurrences(of: "_u", with: "")
            if !ReplayTests.replayed.contains(base) { without.append(name) }
        }
        print("no replay data, because the fixture tables have no row for them: "
            + without.joined(separator: " "))
    }
}
