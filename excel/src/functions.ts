import { call, engine } from "./engine.ts";

/**
 * Complete elliptic integral of the first kind K(m).
 * @customfunction ELLIPK
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @returns K(m), dimensionless.
 */
export function ellipk(m: number): number {
  return call(() => engine().f64.ellipk(m));
}

/**
 * Complete elliptic integral of the second kind E(m).
 * @customfunction ELLIPE
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @returns E(m), dimensionless.
 */
export function ellipe(m: number): number {
  return call(() => engine().f64.ellipe(m));
}

/**
 * Carlson's symmetric first-kind integral RF(x, y, z).
 * @customfunction CARLSON_RF
 * @param x Finite and nonnegative, dimensionless; at most one of x, y, z is zero.
 * @param y Finite and nonnegative, dimensionless.
 * @param z Finite and nonnegative, dimensionless.
 * @returns RF(x, y, z), dimensionless.
 */
export function carlson_rf(x: number, y: number, z: number): number {
  return call(() => engine().f64.carlsonRf(x, y, z));
}

/**
 * Carlson's symmetric second-kind integral RD(x, y, z).
 * @customfunction CARLSON_RD
 * @param x Finite and nonnegative, dimensionless; at most one of x, y is zero.
 * @param y Finite and nonnegative, dimensionless.
 * @param z Finite and greater than zero, dimensionless.
 * @returns RD(x, y, z), dimensionless.
 */
export function carlson_rd(x: number, y: number, z: number): number {
  return call(() => engine().f64.carlsonRd(x, y, z));
}

/**
 * Carlson degenerate integral RC, including its real principal value.
 * @customfunction CARLSON_RC
 * @param x Finite dimensionless argument, nonnegative.
 * @param y Finite dimensionless argument, nonzero; negative selects principal value.
 * @returns Dimensionless value.
 */
export function carlson_rc(x: number, y: number): number {
  return call(() => engine().f64.carlsonRc(x, y));
}
/**
 * Real incomplete first-kind integral F(phi|m).
 * @customfunction ELLIPF
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @returns Dimensionless value.
 */
export function ellipf(phi: number, m: number): number {
  return call(() => engine().f64.ellipf(phi, m));
}
/**
 * Real incomplete second-kind integral E(phi|m).
 * @customfunction ELLIPE_INCOMPLETE
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @returns Dimensionless value.
 */
export function ellipe_incomplete(phi: number, m: number): number {
  return call(() => engine().f64.ellipeIncomplete(phi, m));
}
/**
 * Carlson symmetric third-kind integral RJ(x,y,z,p).
 * @customfunction CARLSON_RJ
 * @param x Finite nonnegative dimensionless argument; at most one of x, y, z is zero.
 * @param y Finite nonnegative dimensionless argument.
 * @param z Finite nonnegative dimensionless argument.
 * @param p Finite dimensionless argument, greater than zero.
 * @returns Dimensionless value.
 */
export function carlson_rj(x: number, y: number, z: number, p: number): number {
  return call(() => engine().f64.carlsonRj(x, y, z, p));
}
/**
 * Carlson symmetric second-kind integral RG(x,y,z).
 * @customfunction CARLSON_RG
 * @param x Finite nonnegative dimensionless argument.
 * @param y Finite nonnegative dimensionless argument.
 * @param z Finite nonnegative dimensionless argument.
 * @returns Dimensionless value.
 */
export function carlson_rg(x: number, y: number, z: number): number {
  return call(() => engine().f64.carlsonRg(x, y, z));
}
/**
 * Complete real third-kind integral Pi(n|m).
 * @customfunction ELLIPPI
 * @param n Finite dimensionless characteristic, less than 1.
 * @param m Dimensionless parameter m = k^2, finite; less than 1.
 * @returns Dimensionless value.
 */
export function ellippi(n: number, m: number): number {
  return call(() => engine().f64.ellippi(n, m));
}
/**
 * Real incomplete third-kind integral Pi(n;phi|m).
 * @customfunction ELLIPPI_INCOMPLETE
 * @param n Finite dimensionless characteristic, less than 1.
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @returns Dimensionless value.
 */
export function ellippi_incomplete(n: number, phi: number, m: number): number {
  return call(() => engine().f64.ellippiIncomplete(n, phi, m));
}
/**
 * Jacobi sn, cn, dn of a real argument.
 * @customfunction JACOBI_SN_CN_DN
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns One dimensionless row: sn, cn, dn.
 */
export function jacobi_sn_cn_dn(u: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiSnCnDn(u, m));
  return [[v.sn, v.cn, v.dn]];
}
/**
 * Jacobi sn of a real argument.
 * @customfunction JACOBI_SN
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_sn(u: number, m: number): number {
  return call(() => engine().f64.jacobiSn(u, m));
}
/**
 * Jacobi cn of a real argument.
 * @customfunction JACOBI_CN
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_cn(u: number, m: number): number {
  return call(() => engine().f64.jacobiCn(u, m));
}
/**
 * Jacobi dn of a real argument.
 * @customfunction JACOBI_DN
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_dn(u: number, m: number): number {
  return call(() => engine().f64.jacobiDn(u, m));
}
/**
 * Jacobi sn, cn, dn of a real argument.
 * @customfunction JACOBI_SN_CN_DN_ANY_M
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @returns One dimensionless row: sn, cn, dn.
 */
export function jacobi_sn_cn_dn_any_m(u: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiSnCnDnAnyM(u, m));
  return [[v.sn, v.cn, v.dn]];
}
/**
 * Jacobi sn of a real argument.
 * @customfunction JACOBI_SN_ANY_M
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @returns Dimensionless value.
 */
export function jacobi_sn_any_m(u: number, m: number): number {
  return call(() => engine().f64.jacobiSnAnyM(u, m));
}
/**
 * Jacobi cn of a real argument.
 * @customfunction JACOBI_CN_ANY_M
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @returns Dimensionless value.
 */
export function jacobi_cn_any_m(u: number, m: number): number {
  return call(() => engine().f64.jacobiCnAnyM(u, m));
}
/**
 * Jacobi dn of a real argument.
 * @customfunction JACOBI_DN_ANY_M
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @returns Dimensionless value.
 */
export function jacobi_dn_any_m(u: number, m: number): number {
  return call(() => engine().f64.jacobiDnAnyM(u, m));
}
/**
 * Continuous Jacobi amplitude in radians.
 * @customfunction JACOBI_AM
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Amplitude, radians.
 */
export function jacobi_am(u: number, m: number): number {
  return call(() => engine().f64.jacobiAm(u, m));
}
/**
 * Principal inverse Jacobi sine.
 * @customfunction JACOBI_ARCSN
 * @param x Finite dimensionless value in [-1, 1].
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_arcsn(x: number, m: number): number {
  return call(() => engine().f64.jacobiArcsn(x, m));
}
/**
 * Principal inverse Jacobi cosine.
 * @customfunction JACOBI_ARCCN
 * @param x Finite dimensionless value in [-1, 1].
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_arccn(x: number, m: number): number {
  return call(() => engine().f64.jacobiArccn(x, m));
}
/**
 * Principal inverse Jacobi delta amplitude.
 * @customfunction JACOBI_ARCDN
 * @param x Finite dimensionless value in [sqrt(1 - m), 1].
 * @param m Dimensionless parameter m = k^2, finite; (0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_arcdn(x: number, m: number): number {
  return call(() => engine().f64.jacobiArcdn(x, m));
}
/**
 * Jacobi epsilon E(am(u|m)|m).
 * @customfunction JACOBI_EPSILON
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_epsilon(u: number, m: number): number {
  return call(() => engine().f64.jacobiEpsilon(u, m));
}
/**
 * Jacobi zeta epsilon(u) - u E(m) / K(m).
 * @customfunction JACOBI_ZETA
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns Dimensionless value.
 */
export function jacobi_zeta(u: number, m: number): number {
  return call(() => engine().f64.jacobiZeta(u, m));
}
/**
 * Jacobi sn, cn, dn of a complex argument.
 * @customfunction JACOBI_SN_CN_DN_COMPLEX
 * @param zRe Finite dimensionless real part of z.
 * @param zIm Finite dimensionless imaginary part of z.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns One dimensionless row: sn.re, sn.im, cn.re, cn.im, dn.re, dn.im.
 */
export function jacobi_sn_cn_dn_complex(zRe: number, zIm: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiSnCnDnComplex(zRe, zIm, m));
  return [[v.sn.re, v.sn.im, v.cn.re, v.cn.im, v.dn.re, v.dn.im]];
}
/**
 * Jacobi sn of a complex argument.
 * @customfunction JACOBI_SN_COMPLEX
 * @param zRe Finite dimensionless real part of z.
 * @param zIm Finite dimensionless imaginary part of z.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns One dimensionless row: re, im.
 */
export function jacobi_sn_complex(zRe: number, zIm: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiSnComplex(zRe, zIm, m));
  return [[v.re, v.im]];
}
/**
 * Jacobi cn of a complex argument.
 * @customfunction JACOBI_CN_COMPLEX
 * @param zRe Finite dimensionless real part of z.
 * @param zIm Finite dimensionless imaginary part of z.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns One dimensionless row: re, im.
 */
export function jacobi_cn_complex(zRe: number, zIm: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiCnComplex(zRe, zIm, m));
  return [[v.re, v.im]];
}
/**
 * Jacobi dn of a complex argument.
 * @customfunction JACOBI_DN_COMPLEX
 * @param zRe Finite dimensionless real part of z.
 * @param zIm Finite dimensionless imaginary part of z.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @returns One dimensionless row: re, im.
 */
export function jacobi_dn_complex(zRe: number, zIm: number, m: number): number[][] {
  const v = call(() => engine().f64.jacobiDnComplex(zRe, zIm, m));
  return [[v.re, v.im]];
}

/** Reduce a period ratio to the modular fundamental domain.
 * @customfunction REDUCE_TAU
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: tau.re, tau.im, a, b, c, d, eta_root (index 0 to 23).
 */
export function reduce_tau(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.reduceTau(tauRe, tauIm));
  return [[v.tau.re, v.tau.im, v.a, v.b, v.c, v.d, v.eta_root]];
}
/** Dedekind eta of a period ratio.
 * @customfunction DEDEKIND_ETA
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function dedekind_eta(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.dedekindEta(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Normalized weight-2 Eisenstein series.
 * @customfunction EISENSTEIN_E2
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function eisenstein_e2(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.eisensteinE2(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Elliptic nome q(m), with m = k^2.
 * @customfunction NOME
 * @param m Finite dimensionless parameter m = k^2, in [0, 1].
 * @returns Dimensionless value.
 */
export function nome(m: number): number {
  return call(() => engine().f64.nome(m));
}
/** Elliptic parameter m(q) from the real nome.
 * @customfunction PARAMETER_FROM_NOME
 * @param q Finite dimensionless nome q, in [0, 1].
 * @returns Dimensionless value.
 */
export function parameter_from_nome(q: number): number {
  return call(() => engine().f64.parameterFromNome(q));
}
/** Jacobi theta1 with the principal nome branch.
 * @customfunction THETA1
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta1(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta1(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Jacobi theta2 with the principal nome branch.
 * @customfunction THETA2
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta2(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta2(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Jacobi theta3 with the principal nome branch.
 * @customfunction THETA3
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta3(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta3(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Jacobi theta4 with the principal nome branch.
 * @customfunction THETA4
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta4(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta4(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Derivative of Jacobi theta1 with respect to z.
 * @customfunction THETA1_PRIME
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta1_prime(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta1Prime(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Derivative of Jacobi theta2 with respect to z.
 * @customfunction THETA2_PRIME
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta2_prime(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta2Prime(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Derivative of Jacobi theta3 with respect to z.
 * @customfunction THETA3_PRIME
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta3_prime(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta3Prime(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Derivative of Jacobi theta4 with respect to z.
 * @customfunction THETA4_PRIME
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param qRe Finite real part of dimensionless q = exp(i pi tau), |q| <= 0.6.
 * @param qIm Finite imaginary part of dimensionless q, |q| <= 0.6.
 * @returns One dimensionless row: re, im.
 */
export function theta4_prime(zRe: number, zIm: number, qRe: number, qIm: number): number[][] {
  const v = call(() => engine().f64.theta4Prime(zRe, zIm, qRe, qIm));
  return [[v.re, v.im]];
}
/** Four Jacobi theta values with continuous tau phase.
 * @customfunction THETA_TAU
 * @param zRe Finite real part of z, radians.
 * @param zIm Finite imaginary part of z, radians.
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: theta1.re, theta1.im, theta2.re, theta2.im, theta3.re, theta3.im, theta4.re, theta4.im.
 */
export function theta_tau(zRe: number, zIm: number, tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.thetaTau(zRe, zIm, tauRe, tauIm));
  return [v.flatMap((value) => [value.re, value.im])];
}
/** Normalized weight-4 Eisenstein series.
 * @customfunction EISENSTEIN_E4
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function eisenstein_e4(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.eisensteinE4(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Normalized weight-6 Eisenstein series.
 * @customfunction EISENSTEIN_E6
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function eisenstein_e6(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.eisensteinE6(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Modular discriminant Delta = eta^24.
 * @customfunction MODULAR_DISCRIMINANT
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function modular_discriminant(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.modularDiscriminant(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Klein invariant normalized by j(i) = 1728.
 * @customfunction KLEIN_J
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function klein_j(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.kleinJ(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Weierstrass invariant g2 of the lattice Z + Z tau.
 * @customfunction WEIERSTRASS_G2
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_g2(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.weierstrassG2(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Weierstrass invariant g3 of the lattice Z + Z tau.
 * @customfunction WEIERSTRASS_G3
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_g3(tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.weierstrassG3(tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Weierstrass p of the lattice Z + Z tau.
 * @customfunction WEIERSTRASS_P
 * @param zRe Finite real part of z, dimensionless lattice units; away from lattice poles.
 * @param zIm Finite imaginary part of z, dimensionless lattice units; away from lattice poles.
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_p(zRe: number, zIm: number, tauRe: number, tauIm: number): number[][] {
  const v = call(() => engine().f64.weierstrassP(zRe, zIm, tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Derivative of Weierstrass p with respect to z.
 * @customfunction WEIERSTRASS_P_PRIME
 * @param zRe Finite real part of z, dimensionless lattice units; away from lattice poles.
 * @param zIm Finite imaginary part of z, dimensionless lattice units; away from lattice poles.
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_p_prime(
  zRe: number,
  zIm: number,
  tauRe: number,
  tauIm: number,
): number[][] {
  const v = call(() => engine().f64.weierstrassPPrime(zRe, zIm, tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Weierstrass zeta of the lattice Z + Z tau.
 * @customfunction WEIERSTRASS_ZETA
 * @param zRe Finite real part of z, dimensionless lattice units; away from lattice poles.
 * @param zIm Finite imaginary part of z, dimensionless lattice units; away from lattice poles.
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_zeta(
  zRe: number,
  zIm: number,
  tauRe: number,
  tauIm: number,
): number[][] {
  const v = call(() => engine().f64.weierstrassZeta(zRe, zIm, tauRe, tauIm));
  return [[v.re, v.im]];
}
/** Weierstrass sigma normalized by sigma(z) ~ z.
 * @customfunction WEIERSTRASS_SIGMA
 * @param zRe Finite real part of z, dimensionless lattice units.
 * @param zIm Finite imaginary part of z, dimensionless lattice units.
 * @param tauRe Finite real part of the dimensionless period ratio.
 * @param tauIm Finite imaginary part of the dimensionless period ratio, greater than zero.
 * @returns One dimensionless row: re, im.
 */
export function weierstrass_sigma(
  zRe: number,
  zIm: number,
  tauRe: number,
  tauIm: number,
): number[][] {
  const v = call(() => engine().f64.weierstrassSigma(zRe, zIm, tauRe, tauIm));
  return [[v.re, v.im]];
}
