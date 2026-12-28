// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathEllipticModular

/// The C function `rm_elliptic_ellipk`.
public func ellipk(m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipk(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipk_f32`.
public func ellipk(m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipk_f32(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipe`.
public func ellipe(m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipe_f32`.
public func ellipe(m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_f32(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_nome`.
public func nome(m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_nome(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_nome_f32`.
public func nome(m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_nome_f32(m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_parameter_from_nome`.
public func parameterFromNome(q: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_parameter_from_nome(q, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_parameter_from_nome_f32`.
public func parameterFromNome(q: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_parameter_from_nome_f32(q, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_sn`.
public func jacobiSn(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_sn_f32`.
public func jacobiSn(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_cn`.
public func jacobiCn(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_cn_f32`.
public func jacobiCn(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_dn`.
public func jacobiDn(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_dn_f32`.
public func jacobiDn(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_am`.
public func jacobiAm(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_am(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_am_f32`.
public func jacobiAm(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_am_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn`.
public func jacobiSnCnDn(u: Double, m: Double) throws -> SnCnDn {
    var out = rm_elliptic_sn_cn_dn()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn(u, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDn(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_f32`.
public func jacobiSnCnDn(u: Float, m: Float) throws -> SnCnDnF32 {
    var out = rm_elliptic_sn_cn_dn_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_complex`.
public func jacobiSnComplex(z: Complex, m: Double) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_complex(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_jacobi_sn_complex_f32`.
public func jacobiSnComplex(z: ComplexF32, m: Float) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_complex_f32(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_jacobi_cn_complex`.
public func jacobiCnComplex(z: Complex, m: Double) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_complex(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_jacobi_cn_complex_f32`.
public func jacobiCnComplex(z: ComplexF32, m: Float) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_complex_f32(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_jacobi_dn_complex`.
public func jacobiDnComplex(z: Complex, m: Double) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_complex(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_jacobi_dn_complex_f32`.
public func jacobiDnComplex(z: ComplexF32, m: Float) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_complex_f32(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_complex`.
public func jacobiSnCnDnComplex(z: Complex, m: Double) throws -> SnCnDnComplex {
    var out = rm_elliptic_sn_cn_dn_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_complex(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnComplex(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_complex_f32`.
public func jacobiSnCnDnComplex(z: ComplexF32, m: Float) throws -> SnCnDnComplexF32 {
    var out = rm_elliptic_sn_cn_dn_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_complex_f32(z.cValue, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnComplexF32(out)
}

/// The C function `rm_elliptic_theta1`.
public func theta1(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta1(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta1_f32`.
public func theta1(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta1_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta2`.
public func theta2(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta2(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta2_f32`.
public func theta2(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta2_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta3`.
public func theta3(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta3(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta3_f32`.
public func theta3(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta3_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta4`.
public func theta4(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta4(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta4_f32`.
public func theta4(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta4_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_dedekind_eta`.
public func dedekindEta(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_dedekind_eta(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_dedekind_eta_f32`.
public func dedekindEta(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_dedekind_eta_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_eisenstein_e2`.
public func eisensteinE2(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e2(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_eisenstein_e2_f32`.
public func eisensteinE2(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e2_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_eisenstein_e4`.
public func eisensteinE4(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e4(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_eisenstein_e4_f32`.
public func eisensteinE4(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e4_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_eisenstein_e6`.
public func eisensteinE6(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e6(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_eisenstein_e6_f32`.
public func eisensteinE6(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_eisenstein_e6_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_modular_discriminant`.
public func modularDiscriminant(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_modular_discriminant(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_modular_discriminant_f32`.
public func modularDiscriminant(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_modular_discriminant_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_klein_j`.
public func kleinJ(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_klein_j(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_klein_j_f32`.
public func kleinJ(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_klein_j_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_weierstrass_g2`.
public func weierstrassG2(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_g2(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_g2_f32`.
public func weierstrassG2(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_g2_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_weierstrass_g3`.
public func weierstrassG3(tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_g3(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_g3_f32`.
public func weierstrassG3(tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_g3_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_weierstrass_p`.
public func weierstrassP(z: Complex, tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_p(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_p_f32`.
public func weierstrassP(z: ComplexF32, tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_p_f32(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_weierstrass_p_prime`.
public func weierstrassPPrime(z: Complex, tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_p_prime(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_p_prime_f32`.
public func weierstrassPPrime(z: ComplexF32, tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_p_prime_f32(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_reduce_tau`.
public func reduceTau(tau: Complex) throws -> Reduced {
    var out = rm_elliptic_reduced()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_reduce_tau(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Reduced(out)
}

/// The C function `rm_elliptic_reduce_tau_f32`.
public func reduceTau(tau: ComplexF32) throws -> ReducedF32 {
    var out = rm_elliptic_reduced_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_reduce_tau_f32(tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ReducedF32(out)
}

/// The C function `rm_elliptic_automorphy_factor`.
public func automorphyFactor(r: Reduced, tau: Complex) throws -> Complex {
    var rC = r.cValue
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_automorphy_factor(&rC, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_automorphy_factor_f32`.
public func automorphyFactor(r: ReducedF32, tau: ComplexF32) throws -> ComplexF32 {
    var rC = r.cValue
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_automorphy_factor_f32(&rC, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_carlson_rf`.
public func carlsonRf(x: Double, y: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rf(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rf_f32`.
public func carlsonRf(x: Float, y: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rf_f32(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rd`.
public func carlsonRd(x: Double, y: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rd(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rd_f32`.
public func carlsonRd(x: Float, y: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rd_f32(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rc`.
public func carlsonRc(x: Double, y: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rc(x, y, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rc_f32`.
public func carlsonRc(x: Float, y: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rc_f32(x, y, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipf`.
public func ellipf(phi: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipf(phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipf_f32`.
public func ellipf(phi: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipf_f32(phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipe_incomplete`.
public func ellipeIncomplete(phi: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_incomplete(phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellipe_incomplete_f32`.
public func ellipeIncomplete(phi: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_incomplete_f32(phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rj`.
public func carlsonRj(x: Double, y: Double, z: Double, p: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rj(x, y, z, p, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rj_f32`.
public func carlsonRj(x: Float, y: Float, z: Float, p: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rj_f32(x, y, z, p, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rg`.
public func carlsonRg(x: Double, y: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rg(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_carlson_rg_f32`.
public func carlsonRg(x: Float, y: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rg_f32(x, y, z, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellippi`.
public func ellippi(n: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi(n, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellippi_f32`.
public func ellippi(n: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_f32(n, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellippi_incomplete`.
public func ellippiIncomplete(n: Double, phi: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_incomplete(n, phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_ellippi_incomplete_f32`.
public func ellippiIncomplete(n: Float, phi: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_incomplete_f32(n, phi, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_any_m`.
public func jacobiSnCnDnAnyM(u: Double, m: Double) throws -> SnCnDn {
    var out = rm_elliptic_sn_cn_dn()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_any_m(u, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDn(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_any_m_f32`.
public func jacobiSnCnDnAnyM(u: Float, m: Float) throws -> SnCnDnF32 {
    var out = rm_elliptic_sn_cn_dn_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_any_m_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_any_m`.
public func jacobiSnAnyM(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_any_m(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_sn_any_m_f32`.
public func jacobiSnAnyM(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_any_m_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_cn_any_m`.
public func jacobiCnAnyM(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_any_m(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_cn_any_m_f32`.
public func jacobiCnAnyM(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_any_m_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_dn_any_m`.
public func jacobiDnAnyM(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_any_m(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_dn_any_m_f32`.
public func jacobiDnAnyM(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_any_m_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arcsn`.
public func jacobiArcsn(x: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcsn(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arcsn_f32`.
public func jacobiArcsn(x: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcsn_f32(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arccn`.
public func jacobiArccn(x: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arccn(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arccn_f32`.
public func jacobiArccn(x: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arccn_f32(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arcdn`.
public func jacobiArcdn(x: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcdn(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_arcdn_f32`.
public func jacobiArcdn(x: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcdn_f32(x, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_epsilon`.
public func jacobiEpsilon(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_epsilon(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_epsilon_f32`.
public func jacobiEpsilon(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_epsilon_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_zeta`.
public func jacobiZeta(u: Double, m: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_zeta(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_jacobi_zeta_f32`.
public func jacobiZeta(u: Float, m: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_zeta_f32(u, m, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_theta1_prime`.
public func theta1Prime(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta1_prime(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta1_prime_f32`.
public func theta1Prime(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta1_prime_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta2_prime`.
public func theta2Prime(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta2_prime(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta2_prime_f32`.
public func theta2Prime(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta2_prime_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta3_prime`.
public func theta3Prime(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta3_prime(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta3_prime_f32`.
public func theta3Prime(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta3_prime_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta4_prime`.
public func theta4Prime(z: Complex, q: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta4_prime(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_theta4_prime_f32`.
public func theta4Prime(z: ComplexF32, q: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta4_prime_f32(z.cValue, q.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_theta_tau`.
public func thetaTau(z: Complex, tau: Complex) throws -> Theta {
    var out = rm_elliptic_theta()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta_tau(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Theta(out)
}

/// The C function `rm_elliptic_theta_tau_f32`.
public func thetaTau(z: ComplexF32, tau: ComplexF32) throws -> ThetaF32 {
    var out = rm_elliptic_theta_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_theta_tau_f32(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ThetaF32(out)
}

/// The C function `rm_elliptic_weierstrass_zeta`.
public func weierstrassZeta(z: Complex, tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_zeta(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_zeta_f32`.
public func weierstrassZeta(z: ComplexF32, tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_zeta_f32(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_weierstrass_sigma`.
public func weierstrassSigma(z: Complex, tau: Complex) throws -> Complex {
    var out = rm_elliptic_complex()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_sigma(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return Complex(out)
}

/// The C function `rm_elliptic_weierstrass_sigma_f32`.
public func weierstrassSigma(z: ComplexF32, tau: ComplexF32) throws -> ComplexF32 {
    var out = rm_elliptic_complex_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_weierstrass_sigma_f32(z.cValue, tau.cValue, &out, &detail)
    try checkCode(code, detail)
    return ComplexF32(out)
}

/// The C function `rm_elliptic_curve_discriminant`.
public func curveDiscriminant(a: Int64, b: Int64) throws -> I128 {
    var out = rm_elliptic_i128()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_discriminant(a, b, &out, &detail)
    try checkCode(code, detail)
    return I128(out)
}

/// The C function `rm_elliptic_curve_j_invariant`.
public func curveJInvariant(a: Int64, b: Int64) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_j_invariant(a, b, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_curve_j_invariant_fraction`.
public func curveJInvariantFraction(a: Int64, b: Int64) throws -> Fraction {
    var out = rm_elliptic_fraction()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_j_invariant_fraction(a, b, &out, &detail)
    try checkCode(code, detail)
    return Fraction(out)
}

/// The C function `rm_elliptic_curve_is_on_curve`.
public func curveIsOnCurve(a: Int64, b: Int64, p: UInt64, pt: Point) throws -> Int32 {
    var out: Int32 = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_is_on_curve(a, b, p, pt.cValue, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_curve_neg`.
public func curveNeg(a: Int64, b: Int64, p: UInt64, pt: Point) throws -> Point {
    var out = rm_elliptic_point()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_neg(a, b, p, pt.cValue, &out, &detail)
    try checkCode(code, detail)
    return Point(out)
}

/// The C function `rm_elliptic_curve_add`.
public func curveAdd(a: Int64, b: Int64, p: UInt64, p1: Point, p2: Point) throws -> Point {
    var out = rm_elliptic_point()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_add(a, b, p, p1.cValue, p2.cValue, &out, &detail)
    try checkCode(code, detail)
    return Point(out)
}

/// The C function `rm_elliptic_curve_double`.
public func curveDouble(a: Int64, b: Int64, p: UInt64, pt: Point) throws -> Point {
    var out = rm_elliptic_point()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_double(a, b, p, pt.cValue, &out, &detail)
    try checkCode(code, detail)
    return Point(out)
}

/// The C function `rm_elliptic_curve_scalar_mul`.
public func curveScalarMul(a: Int64, b: Int64, p: UInt64, pt: Point, k: UInt64) throws -> Point {
    var out = rm_elliptic_point()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_scalar_mul(a, b, p, pt.cValue, k, &out, &detail)
    try checkCode(code, detail)
    return Point(out)
}

/// The C function `rm_elliptic_curve_point_count`. The package makes the work buffer.
public func curvePointCount(a: Int64, b: Int64, p: UInt64) throws -> UInt64 {
    var work = [UInt64](repeating: 0, count: max(1, curvePointCountWorkLen(p: p)))
    var out: UInt64 = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_point_count(a, b, p, &work, work.count, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_curve_point_count_legendre`.
public func curvePointCountLegendre(a: Int64, b: Int64, p: UInt64) throws -> UInt64 {
    var out: UInt64 = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_point_count_legendre(a, b, p, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_curve_point_count_bsgs`. The package makes the work buffer.
public func curvePointCountBsgs(a: Int64, b: Int64, p: UInt64) throws -> UInt64 {
    var work = [UInt64](repeating: 0, count: max(1, curvePointCountWorkLen(p: p)))
    var out: UInt64 = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_curve_point_count_bsgs(a, b, p, &work, work.count, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_frobenius_trace`.
public func frobeniusTrace(p: UInt64, count: UInt64) throws -> Int64 {
    var out: Int64 = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_frobenius_trace(p, count, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_sato_tate_angle`.
public func satoTateAngle(aP: Int64, p: UInt64) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_sato_tate_angle(aP, p, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_euler_factor`.
public func eulerFactor(aP: Int64, p: UInt64, good: Int32, s: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_euler_factor(aP, p, good, s, &out, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_l_coefficients`.
public func lCoefficients(ap: [Int64], bad: [UInt8]) throws -> [Int64] {
    var out = [Int64](repeating: 0, count: ap.count)
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_l_coefficients(
        ap, bad, ap.count, &out, out.count, &detail)
    try checkCode(code, detail)
    return out
}

/// The C function `rm_elliptic_l_series`.
public func lSeries(coeffs: [Int64], s: Double) throws -> LValue {
    var out = rm_elliptic_l_value()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_l_series(coeffs, coeffs.count, s, &out, &detail)
    try checkCode(code, detail)
    return LValue(out)
}

/// The C function `rm_elliptic_l_value_at_1`.
public func lValueAt1(
    coeffs: [Int64], conductor: UInt64, rootNumber: Int32) throws -> LValue {
    var out = rm_elliptic_l_value()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_l_value_at_1(
        coeffs, coeffs.count, conductor, rootNumber, &out, &detail)
    try checkCode(code, detail)
    return LValue(out)
}

/// The C function `rm_elliptic_ellipk_propagate`: arrays in and out.
public func ellipkPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellipk_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellipk_u`.
public func ellipk(m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipk_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellipk_f32_u`.
public func ellipk(m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipk_f32_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_ellipe_propagate`: arrays in and out.
public func ellipePropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellipe_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellipe_u`.
public func ellipe(m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellipe_f32_u`.
public func ellipe(m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_f32_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_nome_propagate`: arrays in and out.
public func nomePropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_nome_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_nome_u`.
public func nome(m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_nome_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_nome_f32_u`.
public func nome(m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_nome_f32_u(m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_parameter_from_nome_propagate`: arrays in and out.
public func parameterFromNomePropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_parameter_from_nome_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_parameter_from_nome_u`.
public func parameterFromNome(q: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_parameter_from_nome_u(q.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_parameter_from_nome_f32_u`.
public func parameterFromNome(q: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_parameter_from_nome_f32_u(q.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_propagate`: arrays in and out.
public func jacobiSnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_sn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_sn_u`.
public func jacobiSn(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_sn_f32_u`.
public func jacobiSn(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_cn_propagate`: arrays in and out.
public func jacobiCnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_cn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_cn_u`.
public func jacobiCn(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_cn_f32_u`.
public func jacobiCn(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_dn_propagate`: arrays in and out.
public func jacobiDnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_dn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_dn_u`.
public func jacobiDn(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_dn_f32_u`.
public func jacobiDn(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_am_propagate`: arrays in and out.
public func jacobiAmPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_am_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_am_u`.
public func jacobiAm(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_am_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_am_f32_u`.
public func jacobiAm(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_am_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_propagate`: arrays in and out.
public func jacobiSnCnDnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_sn_cn_dn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_u`.
public func jacobiSnCnDn(u: Measured, m: Measured) throws -> SnCnDnMeasured {
    var out = rm_elliptic_sn_cn_dn_measured()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnMeasured(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_f32_u`.
public func jacobiSnCnDn(u: MeasuredF32, m: MeasuredF32) throws -> SnCnDnMeasuredF32 {
    var out = rm_elliptic_sn_cn_dn_measured_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnMeasuredF32(out)
}

/// The C function `rm_elliptic_carlson_rf_propagate`: arrays in and out.
public func carlsonRfPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_carlson_rf_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_carlson_rf_u`.
public func carlsonRf(x: Measured, y: Measured, z: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rf_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_carlson_rf_f32_u`.
public func carlsonRf(x: MeasuredF32, y: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rf_f32_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_carlson_rd_propagate`: arrays in and out.
public func carlsonRdPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_carlson_rd_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_carlson_rd_u`.
public func carlsonRd(x: Measured, y: Measured, z: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rd_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_carlson_rd_f32_u`.
public func carlsonRd(x: MeasuredF32, y: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rd_f32_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_carlson_rc_propagate`: arrays in and out.
public func carlsonRcPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_carlson_rc_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_carlson_rc_u`.
public func carlsonRc(x: Measured, y: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rc_u(x.cValue, y.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_carlson_rc_f32_u`.
public func carlsonRc(x: MeasuredF32, y: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rc_f32_u(x.cValue, y.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_ellipf_propagate`: arrays in and out.
public func ellipfPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellipf_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellipf_u`.
public func ellipf(phi: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipf_u(phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellipf_f32_u`.
public func ellipf(phi: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipf_f32_u(phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_ellipe_incomplete_propagate`: arrays in and out.
public func ellipeIncompletePropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellipe_incomplete_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellipe_incomplete_u`.
public func ellipeIncomplete(phi: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_incomplete_u(phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellipe_incomplete_f32_u`.
public func ellipeIncomplete(phi: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellipe_incomplete_f32_u(phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_carlson_rj_propagate`: arrays in and out.
public func carlsonRjPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_carlson_rj_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_carlson_rj_u`.
public func carlsonRj(x: Measured, y: Measured, z: Measured, p: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rj_u(x.cValue, y.cValue, z.cValue, p.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_carlson_rj_f32_u`.
public func carlsonRj(x: MeasuredF32, y: MeasuredF32, z: MeasuredF32, p: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rj_f32_u(x.cValue, y.cValue, z.cValue, p.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_carlson_rg_propagate`: arrays in and out.
public func carlsonRgPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_carlson_rg_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_carlson_rg_u`.
public func carlsonRg(x: Measured, y: Measured, z: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rg_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_carlson_rg_f32_u`.
public func carlsonRg(x: MeasuredF32, y: MeasuredF32, z: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_carlson_rg_f32_u(x.cValue, y.cValue, z.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_ellippi_propagate`: arrays in and out.
public func ellippiPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellippi_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellippi_u`.
public func ellippi(n: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_u(n.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellippi_f32_u`.
public func ellippi(n: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_f32_u(n.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_ellippi_incomplete_propagate`: arrays in and out.
public func ellippiIncompletePropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_ellippi_incomplete_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_ellippi_incomplete_u`.
public func ellippiIncomplete(n: Measured, phi: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_incomplete_u(n.cValue, phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_ellippi_incomplete_f32_u`.
public func ellippiIncomplete(n: MeasuredF32, phi: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_ellippi_incomplete_f32_u(n.cValue, phi.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_any_m_propagate`: arrays in and out.
public func jacobiSnCnDnAnyMPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_sn_cn_dn_any_m_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_any_m_u`.
public func jacobiSnCnDnAnyM(u: Measured, m: Measured) throws -> SnCnDnMeasured {
    var out = rm_elliptic_sn_cn_dn_measured()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_any_m_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnMeasured(out)
}

/// The C function `rm_elliptic_jacobi_sn_cn_dn_any_m_f32_u`.
public func jacobiSnCnDnAnyM(u: MeasuredF32, m: MeasuredF32) throws -> SnCnDnMeasuredF32 {
    var out = rm_elliptic_sn_cn_dn_measured_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_cn_dn_any_m_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return SnCnDnMeasuredF32(out)
}

/// The C function `rm_elliptic_jacobi_sn_any_m_propagate`: arrays in and out.
public func jacobiSnAnyMPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_sn_any_m_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_sn_any_m_u`.
public func jacobiSnAnyM(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_any_m_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_sn_any_m_f32_u`.
public func jacobiSnAnyM(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_sn_any_m_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_cn_any_m_propagate`: arrays in and out.
public func jacobiCnAnyMPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_cn_any_m_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_cn_any_m_u`.
public func jacobiCnAnyM(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_any_m_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_cn_any_m_f32_u`.
public func jacobiCnAnyM(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_cn_any_m_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_dn_any_m_propagate`: arrays in and out.
public func jacobiDnAnyMPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_dn_any_m_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_dn_any_m_u`.
public func jacobiDnAnyM(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_any_m_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_dn_any_m_f32_u`.
public func jacobiDnAnyM(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_dn_any_m_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_arcsn_propagate`: arrays in and out.
public func jacobiArcsnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_arcsn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_arcsn_u`.
public func jacobiArcsn(x: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcsn_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_arcsn_f32_u`.
public func jacobiArcsn(x: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcsn_f32_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_arccn_propagate`: arrays in and out.
public func jacobiArccnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_arccn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_arccn_u`.
public func jacobiArccn(x: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arccn_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_arccn_f32_u`.
public func jacobiArccn(x: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arccn_f32_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_arcdn_propagate`: arrays in and out.
public func jacobiArcdnPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_arcdn_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_arcdn_u`.
public func jacobiArcdn(x: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcdn_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_arcdn_f32_u`.
public func jacobiArcdn(x: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_arcdn_f32_u(x.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_epsilon_propagate`: arrays in and out.
public func jacobiEpsilonPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_epsilon_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_epsilon_u`.
public func jacobiEpsilon(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_epsilon_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_epsilon_f32_u`.
public func jacobiEpsilon(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_epsilon_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}

/// The C function `rm_elliptic_jacobi_zeta_propagate`: arrays in and out.
public func jacobiZetaPropagate(values: [Double], stdDevs: [Double],
    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {
    try propagateCall(outputs: 1, values: values, stdDevs: stdDevs,
        correlation: correlation, wantGradient: wantGradient,
        call: { rm_elliptic_jacobi_zeta_propagate($0, $1, $2, $3, $4, $5, $6, $7) })
}

/// The C function `rm_elliptic_jacobi_zeta_u`.
public func jacobiZeta(u: Measured, m: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_zeta_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOut(out)
}

/// The C function `rm_elliptic_jacobi_zeta_f32_u`.
public func jacobiZeta(u: MeasuredF32, m: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_elliptic_error_detail()
    let code = rm_elliptic_jacobi_zeta_f32_u(u.cValue, m.cValue, &out, &detail)
    try checkCode(code, detail)
    return MeasuredOutF32(out)
}
