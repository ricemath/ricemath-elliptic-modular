import { call, engine, excelError, stdDevOf } from "./engine.ts";
import type { Input, Uncertain, UncertainOut } from "../../wasm/js/elliptic-modular.d.ts";

/** Rows of an uncertain result: value, std_dev, note; an unavailable output has #N/A in the first two cells. */
function row(out: UncertainOut, note: string, reason: string | undefined): unknown[] {
  if (reason !== undefined || out.value === null || out.stdDev === null) {
    const na = excelError("#N/A", reason ?? "output unavailable");
    return [na, na, reason ?? "output unavailable"];
  }
  return [out.value, out.stdDev, note];
}
function one(result: Uncertain): unknown[][] {
  return [row(result, result.warnings.join("; "), result.unavailable.value)];
}
function three(
  result: { sn: UncertainOut; cn: UncertainOut; dn: UncertainOut } & Pick<
    Uncertain,
    "warnings" | "unavailable"
  >,
): unknown[][] {
  const note = result.warnings.join("; ");
  return [
    row(result.sn, note, result.unavailable.sn),
    row(result.cn, note, result.unavailable.cn),
    row(result.dn, note, result.unavailable.dn),
  ];
}
/** Pairs each input with its standard deviation; an empty cell is 0. */
function pair<T extends number[]>(values: [...T], sds: unknown[]): { [K in keyof T]: Input } {
  return values.map((value, i) => ({ value, stdDev: stdDevOf(sds[i]) })) as {
    [K in keyof T]: Input;
  };
}
/**
 * Complete elliptic integral of the first kind K(m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPK_U
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellipk_u(m: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.ellipk(...pair([m], [m_sd]))));
}
/**
 * Complete elliptic integral of the second kind E(m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPE_U
 * @param m Dimensionless parameter m = k^2, finite and at most 1 (negative is valid).
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellipe_u(m: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.ellipe(...pair([m], [m_sd]))));
}
/**
 * Carlson's symmetric first-kind integral RF(x, y, z), with standard deviations: rows of value, std_dev and note.
 * @customfunction CARLSON_RF_U
 * @param x Finite and nonnegative, dimensionless; at most one of x, y, z is zero.
 * @param y Finite and nonnegative, dimensionless.
 * @param z Finite and nonnegative, dimensionless.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param y_sd Standard deviation of y, same unit as y; an empty cell counts as 0.
 * @param z_sd Standard deviation of z, same unit as z; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function carlson_rf_u(
  x: number,
  y: number,
  z: number,
  x_sd: number,
  y_sd: number,
  z_sd: number,
): unknown[][] {
  return one(call(() => engine().f64.carlsonRf(...pair([x, y, z], [x_sd, y_sd, z_sd]))));
}
/**
 * Carlson's symmetric second-kind integral RD(x, y, z), with standard deviations: rows of value, std_dev and note.
 * @customfunction CARLSON_RD_U
 * @param x Finite and nonnegative, dimensionless; at most one of x, y is zero.
 * @param y Finite and nonnegative, dimensionless.
 * @param z Finite and greater than zero, dimensionless.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param y_sd Standard deviation of y, same unit as y; an empty cell counts as 0.
 * @param z_sd Standard deviation of z, same unit as z; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function carlson_rd_u(
  x: number,
  y: number,
  z: number,
  x_sd: number,
  y_sd: number,
  z_sd: number,
): unknown[][] {
  return one(call(() => engine().f64.carlsonRd(...pair([x, y, z], [x_sd, y_sd, z_sd]))));
}
/**
 * Carlson degenerate integral RC, including its real principal value, with standard deviations: rows of value, std_dev and note.
 * @customfunction CARLSON_RC_U
 * @param x Finite dimensionless argument, nonnegative.
 * @param y Finite dimensionless argument, nonzero; negative selects principal value.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param y_sd Standard deviation of y, same unit as y; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function carlson_rc_u(x: number, y: number, x_sd: number, y_sd: number): unknown[][] {
  return one(call(() => engine().f64.carlsonRc(...pair([x, y], [x_sd, y_sd]))));
}
/**
 * Real incomplete first-kind integral F(phi|m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPF_U
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellipf_u(phi: number, m: number, phi_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.ellipf(...pair([phi, m], [phi_sd, m_sd]))));
}
/**
 * Real incomplete second-kind integral E(phi|m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPE_INCOMPLETE_U
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellipe_incomplete_u(
  phi: number,
  m: number,
  phi_sd: number,
  m_sd: number,
): unknown[][] {
  return one(call(() => engine().f64.ellipeIncomplete(...pair([phi, m], [phi_sd, m_sd]))));
}
/**
 * Carlson symmetric third-kind integral RJ(x,y,z,p), with standard deviations: rows of value, std_dev and note.
 * @customfunction CARLSON_RJ_U
 * @param x Finite nonnegative dimensionless argument; at most one of x, y, z is zero.
 * @param y Finite nonnegative dimensionless argument.
 * @param z Finite nonnegative dimensionless argument.
 * @param p Finite dimensionless argument, greater than zero.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param y_sd Standard deviation of y, same unit as y; an empty cell counts as 0.
 * @param z_sd Standard deviation of z, same unit as z; an empty cell counts as 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function carlson_rj_u(
  x: number,
  y: number,
  z: number,
  p: number,
  x_sd: number,
  y_sd: number,
  z_sd: number,
  p_sd: number,
): unknown[][] {
  return one(call(() => engine().f64.carlsonRj(...pair([x, y, z, p], [x_sd, y_sd, z_sd, p_sd]))));
}
/**
 * Carlson symmetric second-kind integral RG(x,y,z), with standard deviations: rows of value, std_dev and note.
 * @customfunction CARLSON_RG_U
 * @param x Finite nonnegative dimensionless argument.
 * @param y Finite nonnegative dimensionless argument.
 * @param z Finite nonnegative dimensionless argument.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param y_sd Standard deviation of y, same unit as y; an empty cell counts as 0.
 * @param z_sd Standard deviation of z, same unit as z; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function carlson_rg_u(
  x: number,
  y: number,
  z: number,
  x_sd: number,
  y_sd: number,
  z_sd: number,
): unknown[][] {
  return one(call(() => engine().f64.carlsonRg(...pair([x, y, z], [x_sd, y_sd, z_sd]))));
}
/**
 * Complete real third-kind integral Pi(n|m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPPI_U
 * @param n Finite dimensionless characteristic, less than 1.
 * @param m Dimensionless parameter m = k^2, finite; less than 1.
 * @param n_sd Standard deviation of n, same unit as n; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellippi_u(n: number, m: number, n_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.ellippi(...pair([n, m], [n_sd, m_sd]))));
}
/**
 * Real incomplete third-kind integral Pi(n;phi|m), with standard deviations: rows of value, std_dev and note.
 * @customfunction ELLIPPI_INCOMPLETE_U
 * @param n Finite dimensionless characteristic, less than 1.
 * @param phi Finite amplitude in radians.
 * @param m Dimensionless parameter m = k^2, finite; at most 1.
 * @param n_sd Standard deviation of n, same unit as n; an empty cell counts as 0.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function ellippi_incomplete_u(
  n: number,
  phi: number,
  m: number,
  n_sd: number,
  phi_sd: number,
  m_sd: number,
): unknown[][] {
  return one(
    call(() => engine().f64.ellippiIncomplete(...pair([n, phi, m], [n_sd, phi_sd, m_sd]))),
  );
}
/**
 * Jacobi sn, cn, dn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_SN_CN_DN_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_sn_cn_dn_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return three(call(() => engine().f64.jacobiSnCnDn(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi sn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_SN_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_sn_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiSn(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi cn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_CN_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_cn_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiCn(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi dn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_DN_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_dn_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiDn(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi sn, cn, dn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_SN_CN_DN_ANY_M_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_sn_cn_dn_any_m_u(
  u: number,
  m: number,
  u_sd: number,
  m_sd: number,
): unknown[][] {
  return three(call(() => engine().f64.jacobiSnCnDnAnyM(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi sn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_SN_ANY_M_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_sn_any_m_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiSnAnyM(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi cn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_CN_ANY_M_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_cn_any_m_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiCnAnyM(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi dn of a real argument, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_DN_ANY_M_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; any finite value.
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_dn_any_m_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiDnAnyM(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Continuous Jacobi amplitude in radians, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_AM_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_am_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiAm(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Principal inverse Jacobi sine, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_ARCSN_U
 * @param x Finite dimensionless value in [-1, 1].
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_arcsn_u(x: number, m: number, x_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiArcsn(...pair([x, m], [x_sd, m_sd]))));
}
/**
 * Principal inverse Jacobi cosine, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_ARCCN_U
 * @param x Finite dimensionless value in [-1, 1].
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_arccn_u(x: number, m: number, x_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiArccn(...pair([x, m], [x_sd, m_sd]))));
}
/**
 * Principal inverse Jacobi delta amplitude, with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_ARCDN_U
 * @param x Finite dimensionless value in [sqrt(1 - m), 1].
 * @param m Dimensionless parameter m = k^2, finite; (0, 1].
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_arcdn_u(x: number, m: number, x_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiArcdn(...pair([x, m], [x_sd, m_sd]))));
}
/**
 * Jacobi epsilon E(am(u|m)|m), with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_EPSILON_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_epsilon_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiEpsilon(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Jacobi zeta epsilon(u) - u E(m) / K(m), with standard deviations: rows of value, std_dev and note.
 * @customfunction JACOBI_ZETA_U
 * @param u Finite dimensionless real argument.
 * @param m Dimensionless parameter m = k^2, finite; [0, 1].
 * @param u_sd Standard deviation of u, same unit as u; an empty cell counts as 0.
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function jacobi_zeta_u(u: number, m: number, u_sd: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.jacobiZeta(...pair([u, m], [u_sd, m_sd]))));
}
/**
 * Elliptic nome q(m), with m = k^2, with standard deviations: rows of value, std_dev and note.
 * @customfunction NOME_U
 * @param m Finite dimensionless parameter m = k^2, in [0, 1].
 * @param m_sd Standard deviation of m, same unit as m; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function nome_u(m: number, m_sd: number): unknown[][] {
  return one(call(() => engine().f64.nome(...pair([m], [m_sd]))));
}
/**
 * Elliptic parameter m(q) from the real nome, with standard deviations: rows of value, std_dev and note.
 * @customfunction PARAMETER_FROM_NOME_U
 * @param q Finite dimensionless nome q, in [0, 1].
 * @param q_sd Standard deviation of q, same unit as q; an empty cell counts as 0.
 * @returns One row (three rows for sn, cn, dn): value, std_dev, note.
 */
export function parameter_from_nome_u(q: number, q_sd: number): unknown[][] {
  return one(call(() => engine().f64.parameterFromNome(...pair([q], [q_sd]))));
}
