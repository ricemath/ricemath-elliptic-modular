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
  return call(() => {
    const v = engine().f64.jacobiSnCnDn(u, m);
    return [[v.sn, v.cn, v.dn]];
  });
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
  return call(() => {
    const v = engine().f64.jacobiSnCnDnAnyM(u, m);
    return [[v.sn, v.cn, v.dn]];
  });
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
  return call(() => {
    const v = engine().f64.jacobiSnCnDnComplex(zRe, zIm, m);
    return [[v.sn.re, v.sn.im, v.cn.re, v.cn.im, v.dn.re, v.dn.im]];
  });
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
  return call(() => {
    const v = engine().f64.jacobiSnComplex(zRe, zIm, m);
    return [[v.re, v.im]];
  });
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
  return call(() => {
    const v = engine().f64.jacobiCnComplex(zRe, zIm, m);
    return [[v.re, v.im]];
  });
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
  return call(() => {
    const v = engine().f64.jacobiDnComplex(zRe, zIm, m);
    return [[v.re, v.im]];
  });
}
