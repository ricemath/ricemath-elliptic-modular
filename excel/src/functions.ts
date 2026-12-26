import { call, engine, refuse } from "./engine.ts";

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

// Curve functions: a whole number with more than 15 digits is text, and a result of that size is text.
const I64: readonly [bigint, bigint] = [-(2n ** 63n), 2n ** 63n - 1n];
const U64: readonly [bigint, bigint] = [0n, 2n ** 64n - 1n];

function whole(v: unknown, name: string, range: readonly [bigint, bigint]): bigint {
  let n: bigint | undefined;
  if (typeof v === "number" && Number.isSafeInteger(v)) {
    n = BigInt(v);
  } else if (typeof v === "string" && /^[+-]?\d+$/.test(v.trim())) {
    n = BigInt(v.trim());
  }
  if (n === undefined) {
    return refuse("#VALUE!", `input ${name}: a whole number, as text of digits`);
  }
  if (n < range[0] || n > range[1]) {
    return refuse("#NUM!", `input ${name}: the whole number is out of range`);
  }
  return n;
}

function cellsOf(v: unknown): unknown[] {
  const cells: unknown[] = Array.isArray(v) ? (v as unknown[]).flat() : [v];
  return cells
    .flatMap((c) => (typeof c === "string" ? c.trim().split(/[\s;]+/) : [c]))
    .filter((c) => c !== "" && c !== null && c !== undefined);
}

function wholeList(v: unknown, name: string): bigint[] {
  return cellsOf(v).map((c) => whole(c, name, I64));
}

function flag(v: unknown, name: string): boolean {
  if (v === true || v === 1 || v === "1") return true;
  if (v === false || v === 0 || v === "0") return false;
  return refuse("#VALUE!", `input ${name}: TRUE or FALSE`);
}

function point(v: unknown, name: string): { infinity?: boolean; x?: bigint; y?: bigint } {
  const parts = (typeof v === "string" ? v.trim() : "").split(/\s+/);
  if (parts.length === 1 && parts[0]?.toLowerCase() === "inf") return { infinity: true };
  if (parts.length === 2) {
    return { x: whole(parts[0], name, U64), y: whole(parts[1], name, U64) };
  }
  return refuse("#VALUE!", `input ${name}: text "x y", or "inf"`);
}

function text(p: { infinity: boolean; x: bigint; y: bigint }): string {
  return p.infinity ? "inf" : `${p.x.toString()} ${p.y.toString()}`;
}

function bound(v: number): number {
  return Number.isFinite(v) ? v : refuse("#N/A", "no bound of the rest is known for this s");
}

/**
 * Exact discriminant -16 (4 A^3 + 27 B^2) of the curve y^2 = x^3 + A x + B.
 * @customfunction CURVE_DISCRIMINANT
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @returns The discriminant as text of digits.
 */
export function curve_discriminant(a: string, b: string): string {
  return call(() =>
    engine()
      .f64.curveDiscriminant(whole(a, "a", I64), whole(b, "b", I64))
      .toString(),
  );
}

/**
 * The j-invariant of the curve y^2 = x^3 + A x + B as a floating-point number.
 * @customfunction CURVE_J_INVARIANT
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @returns The j-invariant, dimensionless.
 */
export function curve_j_invariant(a: string, b: string): number {
  return call(() => engine().f64.curveJInvariant(whole(a, "a", I64), whole(b, "b", I64)));
}

/**
 * The j-invariant of the curve y^2 = x^3 + A x + B as a reduced fraction.
 * @customfunction CURVE_J_INVARIANT_FRACTION
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @returns One row of text: numerator, denominator (the denominator is above zero).
 */
export function curve_j_invariant_fraction(a: string, b: string): string[][] {
  const v = call(() =>
    engine().f64.curveJInvariantFraction(whole(a, "a", I64), whole(b, "b", I64)),
  );
  return [[v.num.toString(), v.den.toString()]];
}

/**
 * Tests if a point is on the curve y^2 = x^3 + A x + B over the prime field F_p.
 * @customfunction CURVE_IS_ON_CURVE
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @param pt Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity.
 * @returns TRUE when the point is on the curve, else FALSE.
 */
export function curve_is_on_curve(a: string, b: string, p: string, pt: string): boolean {
  const q = point(pt, "pt");
  return call(() =>
    engine().f64.curveIsOnCurve(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64), q),
  );
}

/**
 * The negative of a point of the curve over F_p.
 * @customfunction CURVE_NEG
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @param pt Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity.
 * @returns The point as text: "x y", or "inf".
 */
export function curve_neg(a: string, b: string, p: string, pt: string): string {
  const q = point(pt, "pt");
  return text(
    call(() =>
      engine().f64.curveNeg(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64), q),
    ),
  );
}

/**
 * The sum of two points of the curve over F_p.
 * @customfunction CURVE_ADD
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @param p1 First point as text: "x y", or "inf" for the point at infinity.
 * @param p2 Second point as text: "x y", or "inf" for the point at infinity.
 * @returns The point as text: "x y", or "inf".
 */
export function curve_add(a: string, b: string, p: string, p1: string, p2: string): string {
  const q = point(p1, "p1");
  const r = point(p2, "p2");
  return text(
    call(() =>
      engine().f64.curveAdd(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64), q, r),
    ),
  );
}

/**
 * Twice a point of the curve over F_p.
 * @customfunction CURVE_DOUBLE
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @param pt Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity.
 * @returns The point as text: "x y", or "inf".
 */
export function curve_double(a: string, b: string, p: string, pt: string): string {
  const q = point(pt, "pt");
  return text(
    call(() =>
      engine().f64.curveDouble(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64), q),
    ),
  );
}

/**
 * The point k P of the curve over F_p, for a point P and a whole number k.
 * @customfunction CURVE_SCALAR_MUL
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @param pt Point as text: "x y" for the coordinates x and y, or "inf" for the point at infinity.
 * @param k Whole number multiplier, 0 <= k < 2^64; text if it has more than 15 digits.
 * @returns The point as text: "x y", or "inf".
 */
export function curve_scalar_mul(a: string, b: string, p: string, pt: string, k: string): string {
  const q = point(pt, "pt");
  return text(
    call(() =>
      engine().f64.curveScalarMul(
        whole(a, "a", I64),
        whole(b, "b", I64),
        whole(p, "p", U64),
        q,
        whole(k, "k", U64),
      ),
    ),
  );
}

/**
 * The number of points of the curve over F_p; the method follows the size of p.
 * @customfunction CURVE_POINT_COUNT
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @returns The number of points as text of digits.
 */
export function curve_point_count(a: string, b: string, p: string): string {
  return call(() =>
    engine()
      .f64.curvePointCount(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64))
      .toString(),
  );
}

/**
 * The number of points of the curve over F_p by the Legendre sum (use it for small p).
 * @customfunction CURVE_POINT_COUNT_LEGENDRE
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @returns The number of points as text of digits.
 */
export function curve_point_count_legendre(a: string, b: string, p: string): string {
  return call(() =>
    engine()
      .f64.curvePointCountLegendre(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64))
      .toString(),
  );
}

/**
 * The number of points of the curve over F_p by baby steps and giant steps.
 * @customfunction CURVE_POINT_COUNT_BSGS
 * @param a Whole number, coefficient A; text if it has more than 15 digits.
 * @param b Whole number, coefficient B; text if it has more than 15 digits.
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @returns The number of points as text of digits.
 */
export function curve_point_count_bsgs(a: string, b: string, p: string): string {
  return call(() =>
    engine()
      .f64.curvePointCountBsgs(whole(a, "a", I64), whole(b, "b", I64), whole(p, "p", U64))
      .toString(),
  );
}

/**
 * The number of 64-bit work values that the point count of the prime p uses; the add-in makes this memory.
 * @customfunction CURVE_POINT_COUNT_WORK_LEN
 * @param p Prime modulus, 5 <= p < 2^62; text if it has more than 15 digits.
 * @returns The number of work values.
 */
export function curve_point_count_work_len(p: string): number {
  return call(() => engine().f64.curvePointCountWorkLen(whole(p, "p", U64)));
}

/**
 * Tests if a whole number below 2^64 is prime.
 * @customfunction CURVE_IS_PRIME
 * @param n Whole number, 0 <= n < 2^64; text if it has more than 15 digits.
 * @returns TRUE when n is prime, else FALSE.
 */
export function curve_is_prime(n: string): boolean {
  return call(() => engine().f64.curveIsPrime(whole(n, "n", U64)));
}

/**
 * The Frobenius trace a_p = p + 1 - count; the Hasse bound is checked.
 * @customfunction FROBENIUS_TRACE
 * @param p Prime p; text if it has more than 15 digits.
 * @param count Number of points of the curve over F_p; text if it has more than 15 digits.
 * @returns The trace as text of digits.
 */
export function frobenius_trace(p: string, count: string): string {
  return call(() =>
    engine()
      .f64.frobeniusTrace(whole(p, "p", U64), whole(count, "count", U64))
      .toString(),
  );
}

/**
 * The Sato-Tate angle acos(a_p / (2 sqrt p)).
 * @customfunction SATO_TATE_ANGLE
 * @param aP Frobenius trace a_p, a whole number with |a_p| <= 2 sqrt p.
 * @param p Prime p; text if it has more than 15 digits.
 * @returns The angle in radians, from 0 to pi.
 */
export function sato_tate_angle(aP: string, p: string): number {
  return call(() => engine().f64.satoTateAngle(whole(aP, "aP", I64), whole(p, "p", U64)));
}

/**
 * The Euler factor of the L-series at the prime p and the real number s.
 * @customfunction EULER_FACTOR
 * @param aP Frobenius trace a_p, a whole number with |a_p| <= 2 sqrt p.
 * @param p Prime p; text if it has more than 15 digits.
 * @param good TRUE for a prime of good reduction, FALSE for a bad prime (1 and 0 are read as TRUE and FALSE).
 * @param s Finite real number s, dimensionless.
 * @returns The Euler factor, dimensionless.
 */
export function euler_factor(aP: string, p: string, good: boolean, s: number): number {
  const g = flag(good, "good");
  return call(() => engine().f64.eulerFactor(whole(aP, "aP", I64), whole(p, "p", U64), g, s));
}

/**
 * The coefficients a(1) to a(n) of the L-series from the traces. Index i of each list is the number n = i + 1.
 * @customfunction L_COEFFICIENTS
 * @param ap Range or text list of whole numbers: the trace a_p at the prime n, and any value at other n.
 * @param bad Range or text list of 0 or 1 with the same length: 1 where n is a bad prime.
 * @returns One column of text: the coefficients a(1) to a(n).
 */
export function l_coefficients(ap: string[][], bad: number[][]): string[][] {
  const traces = wholeList(ap, "ap");
  const flags = cellsOf(bad).map((c) => flag(c, "bad"));
  const v = call(() => engine().f64.lCoefficients(traces, flags));
  return v.map((c) => [c.toString()]);
}

/**
 * The partial sum of a(n) n^(-s) of the L-series.
 * @customfunction L_SERIES
 * @param coeffs Range or text list of the whole-number coefficients a(1) to a(n).
 * @param s Finite real number s, dimensionless; a bound of the rest is known for s above 11/6.
 * @returns The value of the sum, dimensionless.
 */
export function l_series(coeffs: string[][], s: number): number {
  const c = wholeList(coeffs, "coeffs");
  return call(() => engine().f64.lSeries(c, s)).value;
}

/**
 * A bound of the rest of the L-series sum for the same inputs.
 * @customfunction L_SERIES_TAIL_BOUND
 * @param coeffs Range or text list of the whole-number coefficients a(1) to a(n).
 * @param s Finite real number s, dimensionless; a bound is known only for s above 11/6.
 * @returns The bound of the absolute error, dimensionless; #N/A when no bound is known.
 */
export function l_series_tail_bound(coeffs: string[][], s: number): number {
  const c = wholeList(coeffs, "coeffs");
  return bound(call(() => engine().f64.lSeries(c, s)).tailBound);
}

/**
 * The value L(E, 1) of the L-series at 1 from the coefficients, the conductor and the root number.
 * @customfunction L_VALUE_AT_1
 * @param coeffs Range or text list of the whole-number coefficients a(1) to a(n).
 * @param conductor Conductor N of the curve, a whole number above 0; text if it has more than 15 digits.
 * @param rootNumber Root number w of the curve: 1 or -1.
 * @returns The value, dimensionless.
 */
export function l_value_at_1(coeffs: string[][], conductor: string, rootNumber: number): number {
  const c = wholeList(coeffs, "coeffs");
  return call(() => engine().f64.lValueAt1(c, whole(conductor, "conductor", U64), rootNumber))
    .value;
}

/**
 * A bound of the rest of the sum for L(E, 1) with the same inputs.
 * @customfunction L_VALUE_AT_1_TAIL_BOUND
 * @param coeffs Range or text list of the whole-number coefficients a(1) to a(n).
 * @param conductor Conductor N of the curve, a whole number above 0; text if it has more than 15 digits.
 * @param rootNumber Root number w of the curve: 1 or -1.
 * @returns The bound of the absolute error, dimensionless; #N/A when no bound is known.
 */
export function l_value_at_1_tail_bound(
  coeffs: string[][],
  conductor: string,
  rootNumber: number,
): number {
  const c = wholeList(coeffs, "coeffs");
  return bound(
    call(() => engine().f64.lValueAt1(c, whole(conductor, "conductor", U64), rootNumber)).tailBound,
  );
}
