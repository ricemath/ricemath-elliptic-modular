import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(
    id: string,
    fn: (...args: never[]) => number | string | boolean | (number | string)[][],
  ): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  ELLIPK: functions.ellipk,
  ELLIPE: functions.ellipe,
  CARLSON_RF: functions.carlson_rf,
  CARLSON_RD: functions.carlson_rd,
  CARLSON_RC: functions.carlson_rc,
  ELLIPF: functions.ellipf,
  ELLIPE_INCOMPLETE: functions.ellipe_incomplete,
  CARLSON_RJ: functions.carlson_rj,
  CARLSON_RG: functions.carlson_rg,
  ELLIPPI: functions.ellippi,
  ELLIPPI_INCOMPLETE: functions.ellippi_incomplete,
  JACOBI_SN_CN_DN: functions.jacobi_sn_cn_dn,
  JACOBI_SN: functions.jacobi_sn,
  JACOBI_CN: functions.jacobi_cn,
  JACOBI_DN: functions.jacobi_dn,
  JACOBI_SN_CN_DN_ANY_M: functions.jacobi_sn_cn_dn_any_m,
  JACOBI_SN_ANY_M: functions.jacobi_sn_any_m,
  JACOBI_CN_ANY_M: functions.jacobi_cn_any_m,
  JACOBI_DN_ANY_M: functions.jacobi_dn_any_m,
  JACOBI_AM: functions.jacobi_am,
  JACOBI_ARCSN: functions.jacobi_arcsn,
  JACOBI_ARCCN: functions.jacobi_arccn,
  JACOBI_ARCDN: functions.jacobi_arcdn,
  JACOBI_EPSILON: functions.jacobi_epsilon,
  JACOBI_ZETA: functions.jacobi_zeta,
  JACOBI_SN_CN_DN_COMPLEX: functions.jacobi_sn_cn_dn_complex,
  JACOBI_SN_COMPLEX: functions.jacobi_sn_complex,
  JACOBI_CN_COMPLEX: functions.jacobi_cn_complex,
  JACOBI_DN_COMPLEX: functions.jacobi_dn_complex,
  REDUCE_TAU: functions.reduce_tau,
  DEDEKIND_ETA: functions.dedekind_eta,
  EISENSTEIN_E2: functions.eisenstein_e2,
  NOME: functions.nome,
  PARAMETER_FROM_NOME: functions.parameter_from_nome,
  THETA1: functions.theta1,
  THETA2: functions.theta2,
  THETA3: functions.theta3,
  THETA4: functions.theta4,
  THETA1_PRIME: functions.theta1_prime,
  THETA2_PRIME: functions.theta2_prime,
  THETA3_PRIME: functions.theta3_prime,
  THETA4_PRIME: functions.theta4_prime,
  THETA_TAU: functions.theta_tau,
  EISENSTEIN_E4: functions.eisenstein_e4,
  EISENSTEIN_E6: functions.eisenstein_e6,
  MODULAR_DISCRIMINANT: functions.modular_discriminant,
  KLEIN_J: functions.klein_j,
  WEIERSTRASS_G2: functions.weierstrass_g2,
  WEIERSTRASS_G3: functions.weierstrass_g3,
  WEIERSTRASS_P: functions.weierstrass_p,
  WEIERSTRASS_P_PRIME: functions.weierstrass_p_prime,
  WEIERSTRASS_ZETA: functions.weierstrass_zeta,
  WEIERSTRASS_SIGMA: functions.weierstrass_sigma,
  CURVE_DISCRIMINANT: functions.curve_discriminant,
  CURVE_J_INVARIANT: functions.curve_j_invariant,
  CURVE_J_INVARIANT_FRACTION: functions.curve_j_invariant_fraction,
  CURVE_IS_ON_CURVE: functions.curve_is_on_curve,
  CURVE_NEG: functions.curve_neg,
  CURVE_ADD: functions.curve_add,
  CURVE_DOUBLE: functions.curve_double,
  CURVE_SCALAR_MUL: functions.curve_scalar_mul,
  CURVE_POINT_COUNT: functions.curve_point_count,
  CURVE_POINT_COUNT_LEGENDRE: functions.curve_point_count_legendre,
  CURVE_POINT_COUNT_BSGS: functions.curve_point_count_bsgs,
  CURVE_POINT_COUNT_WORK_LEN: functions.curve_point_count_work_len,
  CURVE_IS_PRIME: functions.curve_is_prime,
  FROBENIUS_TRACE: functions.frobenius_trace,
  SATO_TATE_ANGLE: functions.sato_tate_angle,
  EULER_FACTOR: functions.euler_factor,
  L_COEFFICIENTS: functions.l_coefficients,
  L_SERIES: functions.l_series,
  L_SERIES_TAIL_BOUND: functions.l_series_tail_bound,
  L_VALUE_AT_1: functions.l_value_at_1,
  L_VALUE_AT_1_TAIL_BOUND: functions.l_value_at_1_tail_bound,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_elliptic_modular_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
