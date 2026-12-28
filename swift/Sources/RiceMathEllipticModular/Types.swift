// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathEllipticModular

/// The C type `rm_elliptic_complex`.
public struct Complex: Sendable, Equatable {
    public var re: Double
    public var im: Double
    public init(re: Double, im: Double) {
        self.re = re
        self.im = im
    }
    init(_ raw: rm_elliptic_complex) {
        self.re = raw.re
        self.im = raw.im
    }
    var cValue: rm_elliptic_complex {
        rm_elliptic_complex(re: re, im: im)
    }
}

/// The C type `rm_elliptic_complex_f32`.
public struct ComplexF32: Sendable, Equatable {
    public var re: Float
    public var im: Float
    public init(re: Float, im: Float) {
        self.re = re
        self.im = im
    }
    init(_ raw: rm_elliptic_complex_f32) {
        self.re = raw.re
        self.im = raw.im
    }
    var cValue: rm_elliptic_complex_f32 {
        rm_elliptic_complex_f32(re: re, im: im)
    }
}

/// The C type `rm_elliptic_sn_cn_dn`.
public struct SnCnDn: Sendable, Equatable {
    public var sn: Double
    public var cn: Double
    public var dn: Double
    public init(sn: Double, cn: Double, dn: Double) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn) {
        self.sn = raw.sn
        self.cn = raw.cn
        self.dn = raw.dn
    }
    var cValue: rm_elliptic_sn_cn_dn {
        rm_elliptic_sn_cn_dn(sn: sn, cn: cn, dn: dn)
    }
}

/// The C type `rm_elliptic_sn_cn_dn_f32`.
public struct SnCnDnF32: Sendable, Equatable {
    public var sn: Float
    public var cn: Float
    public var dn: Float
    public init(sn: Float, cn: Float, dn: Float) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn_f32) {
        self.sn = raw.sn
        self.cn = raw.cn
        self.dn = raw.dn
    }
    var cValue: rm_elliptic_sn_cn_dn_f32 {
        rm_elliptic_sn_cn_dn_f32(sn: sn, cn: cn, dn: dn)
    }
}

/// The C type `rm_elliptic_sn_cn_dn_complex`.
public struct SnCnDnComplex: Sendable, Equatable {
    public var sn: Complex
    public var cn: Complex
    public var dn: Complex
    public init(sn: Complex, cn: Complex, dn: Complex) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn_complex) {
        self.sn = Complex(raw.sn)
        self.cn = Complex(raw.cn)
        self.dn = Complex(raw.dn)
    }
    var cValue: rm_elliptic_sn_cn_dn_complex {
        rm_elliptic_sn_cn_dn_complex(sn: sn.cValue, cn: cn.cValue, dn: dn.cValue)
    }
}

/// The C type `rm_elliptic_sn_cn_dn_complex_f32`.
public struct SnCnDnComplexF32: Sendable, Equatable {
    public var sn: ComplexF32
    public var cn: ComplexF32
    public var dn: ComplexF32
    public init(sn: ComplexF32, cn: ComplexF32, dn: ComplexF32) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn_complex_f32) {
        self.sn = ComplexF32(raw.sn)
        self.cn = ComplexF32(raw.cn)
        self.dn = ComplexF32(raw.dn)
    }
    var cValue: rm_elliptic_sn_cn_dn_complex_f32 {
        rm_elliptic_sn_cn_dn_complex_f32(sn: sn.cValue, cn: cn.cValue, dn: dn.cValue)
    }
}

/// The C type `rm_elliptic_theta`.
public struct Theta: Sendable, Equatable {
    public var theta1: Complex
    public var theta2: Complex
    public var theta3: Complex
    public var theta4: Complex
    public init(theta1: Complex, theta2: Complex, theta3: Complex, theta4: Complex) {
        self.theta1 = theta1
        self.theta2 = theta2
        self.theta3 = theta3
        self.theta4 = theta4
    }
    init(_ raw: rm_elliptic_theta) {
        self.theta1 = Complex(raw.theta1)
        self.theta2 = Complex(raw.theta2)
        self.theta3 = Complex(raw.theta3)
        self.theta4 = Complex(raw.theta4)
    }
    var cValue: rm_elliptic_theta {
        rm_elliptic_theta(theta1: theta1.cValue, theta2: theta2.cValue, theta3: theta3.cValue, theta4: theta4.cValue)
    }
}

/// The C type `rm_elliptic_theta_f32`.
public struct ThetaF32: Sendable, Equatable {
    public var theta1: ComplexF32
    public var theta2: ComplexF32
    public var theta3: ComplexF32
    public var theta4: ComplexF32
    public init(theta1: ComplexF32, theta2: ComplexF32, theta3: ComplexF32, theta4: ComplexF32) {
        self.theta1 = theta1
        self.theta2 = theta2
        self.theta3 = theta3
        self.theta4 = theta4
    }
    init(_ raw: rm_elliptic_theta_f32) {
        self.theta1 = ComplexF32(raw.theta1)
        self.theta2 = ComplexF32(raw.theta2)
        self.theta3 = ComplexF32(raw.theta3)
        self.theta4 = ComplexF32(raw.theta4)
    }
    var cValue: rm_elliptic_theta_f32 {
        rm_elliptic_theta_f32(theta1: theta1.cValue, theta2: theta2.cValue, theta3: theta3.cValue, theta4: theta4.cValue)
    }
}

/// The C type `rm_elliptic_reduced`.
public struct Reduced: Sendable, Equatable {
    public var tau: Complex
    public var a: Int64
    public var b: Int64
    public var c: Int64
    public var d: Int64
    public var etaRoot: UInt8
    public init(tau: Complex, a: Int64, b: Int64, c: Int64, d: Int64, etaRoot: UInt8) {
        self.tau = tau
        self.a = a
        self.b = b
        self.c = c
        self.d = d
        self.etaRoot = etaRoot
    }
    init(_ raw: rm_elliptic_reduced) {
        self.tau = Complex(raw.tau)
        self.a = raw.a
        self.b = raw.b
        self.c = raw.c
        self.d = raw.d
        self.etaRoot = raw.eta_root
    }
    var cValue: rm_elliptic_reduced {
        rm_elliptic_reduced(tau: tau.cValue, a: a, b: b, c: c, d: d, eta_root: etaRoot)
    }
}

/// The C type `rm_elliptic_reduced_f32`.
public struct ReducedF32: Sendable, Equatable {
    public var tau: ComplexF32
    public var a: Int64
    public var b: Int64
    public var c: Int64
    public var d: Int64
    public var etaRoot: UInt8
    public init(tau: ComplexF32, a: Int64, b: Int64, c: Int64, d: Int64, etaRoot: UInt8) {
        self.tau = tau
        self.a = a
        self.b = b
        self.c = c
        self.d = d
        self.etaRoot = etaRoot
    }
    init(_ raw: rm_elliptic_reduced_f32) {
        self.tau = ComplexF32(raw.tau)
        self.a = raw.a
        self.b = raw.b
        self.c = raw.c
        self.d = raw.d
        self.etaRoot = raw.eta_root
    }
    var cValue: rm_elliptic_reduced_f32 {
        rm_elliptic_reduced_f32(tau: tau.cValue, a: a, b: b, c: c, d: d, eta_root: etaRoot)
    }
}

/// The C type `rm_elliptic_i128`.
public struct I128: Sendable, Equatable {
    public var lo: UInt64
    public var hi: Int64
    public init(lo: UInt64, hi: Int64) {
        self.lo = lo
        self.hi = hi
    }
    init(_ raw: rm_elliptic_i128) {
        self.lo = raw.lo
        self.hi = raw.hi
    }
    var cValue: rm_elliptic_i128 {
        rm_elliptic_i128(lo: lo, hi: hi)
    }
}

/// The C type `rm_elliptic_fraction`.
public struct Fraction: Sendable, Equatable {
    public var num: I128
    public var den: I128
    public init(num: I128, den: I128) {
        self.num = num
        self.den = den
    }
    init(_ raw: rm_elliptic_fraction) {
        self.num = I128(raw.num)
        self.den = I128(raw.den)
    }
    var cValue: rm_elliptic_fraction {
        rm_elliptic_fraction(num: num.cValue, den: den.cValue)
    }
}

/// The C type `rm_elliptic_point`.
public struct Point: Sendable, Equatable {
    public var infinity: Int32
    public var x: UInt64
    public var y: UInt64
    public init(infinity: Int32, x: UInt64, y: UInt64) {
        self.infinity = infinity
        self.x = x
        self.y = y
    }
    init(_ raw: rm_elliptic_point) {
        self.infinity = raw.infinity
        self.x = raw.x
        self.y = raw.y
    }
    var cValue: rm_elliptic_point {
        rm_elliptic_point(infinity: infinity, x: x, y: y)
    }
}

/// The C type `rm_elliptic_l_value`.
public struct LValue: Sendable, Equatable {
    public var value: Double
    public var tailBound: Double
    public init(value: Double, tailBound: Double) {
        self.value = value
        self.tailBound = tailBound
    }
    init(_ raw: rm_elliptic_l_value) {
        self.value = raw.value
        self.tailBound = raw.tail_bound
    }
    var cValue: rm_elliptic_l_value {
        rm_elliptic_l_value(value: value, tail_bound: tailBound)
    }
}

/// The C type `rm_measured`.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ raw: rm_measured) {
        self.value = raw.value
        self.stdDev = raw.std_dev
    }
    var cValue: rm_measured {
        rm_measured(value: value, std_dev: stdDev)
    }
}

/// The C type `rm_measured_f32`.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ raw: rm_measured_f32) {
        self.value = raw.value
        self.stdDev = raw.std_dev
    }
    var cValue: rm_measured_f32 {
        rm_measured_f32(value: value, std_dev: stdDev)
    }
}

/// The C type `rm_measured_out`.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ raw: rm_measured_out) {
        self.value = raw.value
        self.stdDev = raw.std_dev
        self.note = raw.note
    }
    var cValue: rm_measured_out {
        rm_measured_out(value: value, std_dev: stdDev, note: note)
    }
}

/// The C type `rm_measured_out_f32`.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ raw: rm_measured_out_f32) {
        self.value = raw.value
        self.stdDev = raw.std_dev
        self.note = raw.note
    }
    var cValue: rm_measured_out_f32 {
        rm_measured_out_f32(value: value, std_dev: stdDev, note: note)
    }
}

/// The C type `rm_elliptic_sn_cn_dn_measured`.
public struct SnCnDnMeasured: Sendable, Equatable {
    public var sn: MeasuredOut
    public var cn: MeasuredOut
    public var dn: MeasuredOut
    public init(sn: MeasuredOut, cn: MeasuredOut, dn: MeasuredOut) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn_measured) {
        self.sn = MeasuredOut(raw.sn)
        self.cn = MeasuredOut(raw.cn)
        self.dn = MeasuredOut(raw.dn)
    }
    var cValue: rm_elliptic_sn_cn_dn_measured {
        rm_elliptic_sn_cn_dn_measured(sn: sn.cValue, cn: cn.cValue, dn: dn.cValue)
    }
}

/// The C type `rm_elliptic_sn_cn_dn_measured_f32`.
public struct SnCnDnMeasuredF32: Sendable, Equatable {
    public var sn: MeasuredOutF32
    public var cn: MeasuredOutF32
    public var dn: MeasuredOutF32
    public init(sn: MeasuredOutF32, cn: MeasuredOutF32, dn: MeasuredOutF32) {
        self.sn = sn
        self.cn = cn
        self.dn = dn
    }
    init(_ raw: rm_elliptic_sn_cn_dn_measured_f32) {
        self.sn = MeasuredOutF32(raw.sn)
        self.cn = MeasuredOutF32(raw.cn)
        self.dn = MeasuredOutF32(raw.dn)
    }
    var cValue: rm_elliptic_sn_cn_dn_measured_f32 {
        rm_elliptic_sn_cn_dn_measured_f32(sn: sn.cValue, cn: cn.cValue, dn: dn.cValue)
    }
}
