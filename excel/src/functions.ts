import { call, engine } from './engine.ts';

/**
 * Complete elliptic integral of the first kind K(m).
 * @customfunction ELLIPK
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @returns K(m), dimensionless.
 */
export function ellipk(m: number): number {
  return call(() => engine().f64.ellipk(m) as number);
}

/**
 * Complete elliptic integral of the second kind E(m).
 * @customfunction ELLIPE
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @returns E(m), dimensionless.
 */
export function ellipe(m: number): number {
  return call(() => engine().f64.ellipe(m) as number);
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
  return call(() => engine().f64.carlsonRf(x, y, z) as number);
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
  return call(() => engine().f64.carlsonRd(x, y, z) as number);
}
