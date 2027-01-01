/** Plain WebAssembly adapter; all numerical results come from the module.
 * @typedef {Readonly<{re: number, im: number}>} Complex
 * @typedef {Readonly<{sn: number, cn: number, dn: number}>} SnCnDn
 * @typedef {Readonly<{sn: Complex, cn: Complex, dn: Complex}>} SnCnDnComplex
 * @typedef {Readonly<{tau: Complex, a: number, b: number, c: number, d: number, eta_root: number}>} Reduced
 * @typedef {Readonly<{infinity: boolean, x: bigint, y: bigint}>} CurvePoint
 * @typedef {Readonly<{num: bigint, den: bigint}>} Fraction
 * @typedef {Readonly<{value: number, tailBound: number}>} LValue
 * @typedef {number | Complex | SnCnDn | SnCnDnComplex | Reduced | readonly Complex[]} Result
 * @typedef {((...args: any[]) => any)} Member
 * @typedef {{call: (name: string, args: readonly number[]) => readonly number[]} & Record<string, Member>} Functions
 * @typedef {{memory: WebAssembly.Memory, rm_elliptic_wasm_args: (n: number) => number,
 * rm_elliptic_wasm_call: (n: number) => number, rm_elliptic_wasm_call_f32: (n: number) => number,
 * rm_elliptic_wasm_result_ptr: () => number, rm_elliptic_wasm_result_len: () => number,
 * rm_elliptic_wasm_error_ptr: () => number, rm_elliptic_wasm_function_count: () => number,
 * rm_elliptic_wasm_function_name: (n: number) => number,
 * rm_elliptic_wasm_status_name: (n: number) => number, rm_elliptic_wasm_version: () => number,
 * rm_elliptic_wasm_propagate?: (n: number) => number, rm_elliptic_wasm_note_text?: (n: number) => number}} ABI
 */
import {NUMBER_FORMS} from "./generated-number-forms.js";

export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, UNSUPPORTED: 2, NO_VALUE: 3, NO_CONVERGENCE: 4,
  NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, BAD_CALL: 100,
});

/** A full C status, its kind name, core input field and reason. */
export class EllipticModularError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "EllipticModularError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module name, scalar argument names, result layout. No function numbers.
/** @type {readonly (readonly [string, string, string, string])[]} */
const MEMBERS = [
  ["ellipk", "ellipk", "m", "real"],
  ["ellipe", "ellipe", "m", "real"],
  ["nome", "nome", "m", "real"],
  ["parameterFromNome", "parameter_from_nome", "q", "real"],
  ["jacobiSn", "jacobi_sn", "u m", "real"],
  ["jacobiCn", "jacobi_cn", "u m", "real"],
  ["jacobiDn", "jacobi_dn", "u m", "real"],
  ["jacobiAm", "jacobi_am", "u m", "real"],
  ["jacobiSnCnDn", "jacobi_sn_cn_dn", "u m", "triple"],
  ["jacobiSnComplex", "jacobi_sn_complex", "zRe zIm m", "complex"],
  ["jacobiCnComplex", "jacobi_cn_complex", "zRe zIm m", "complex"],
  ["jacobiDnComplex", "jacobi_dn_complex", "zRe zIm m", "complex"],
  ["jacobiSnCnDnComplex", "jacobi_sn_cn_dn_complex", "zRe zIm m", "complexTriple"],
  ["theta1", "theta1", "zRe zIm qRe qIm", "complex"],
  ["theta2", "theta2", "zRe zIm qRe qIm", "complex"],
  ["theta3", "theta3", "zRe zIm qRe qIm", "complex"],
  ["theta4", "theta4", "zRe zIm qRe qIm", "complex"],
  ["dedekindEta", "dedekind_eta", "tauRe tauIm", "complex"],
  ["eisensteinE4", "eisenstein_e4", "tauRe tauIm", "complex"],
  ["eisensteinE6", "eisenstein_e6", "tauRe tauIm", "complex"],
  ["modularDiscriminant", "modular_discriminant", "tauRe tauIm", "complex"],
  ["kleinJ", "klein_j", "tauRe tauIm", "complex"],
  ["weierstrassG2", "weierstrass_g2", "tauRe tauIm", "complex"],
  ["weierstrassG3", "weierstrass_g3", "tauRe tauIm", "complex"],
  ["weierstrassP", "weierstrass_p", "zRe zIm tauRe tauIm", "complex"],
  ["weierstrassPPrime", "weierstrass_p_prime", "zRe zIm tauRe tauIm", "complex"],
  ["reduceTau", "reduce_tau", "tauRe tauIm", "reduced"],
  ["automorphyFactor", "automorphy_factor", "", "reserved"],
  ["carlsonRf", "carlson_rf", "x y z", "real"],
  ["carlsonRd", "carlson_rd", "x y z", "real"],
  ["carlsonRc", "carlson_rc", "x y", "real"],
  ["ellipf", "ellipf", "phi m", "real"],
  ["ellipeIncomplete", "ellipe_incomplete", "phi m", "real"],
  ["carlsonRj", "carlson_rj", "x y z p", "real"],
  ["carlsonRg", "carlson_rg", "x y z", "real"],
  ["ellippi", "ellippi", "n m", "real"],
  ["ellippiIncomplete", "ellippi_incomplete", "n phi m", "real"],
  ["jacobiSnCnDnAnyM", "jacobi_sn_cn_dn_any_m", "u m", "triple"],
  ["jacobiSnAnyM", "jacobi_sn_any_m", "u m", "real"],
  ["jacobiCnAnyM", "jacobi_cn_any_m", "u m", "real"],
  ["jacobiDnAnyM", "jacobi_dn_any_m", "u m", "real"],
  ["jacobiArcsn", "jacobi_arcsn", "x m", "real"],
  ["jacobiArccn", "jacobi_arccn", "x m", "real"],
  ["jacobiArcdn", "jacobi_arcdn", "x m", "real"],
  ["jacobiEpsilon", "jacobi_epsilon", "u m", "real"],
  ["jacobiZeta", "jacobi_zeta", "u m", "real"],
  ["eisensteinE2", "eisenstein_e2", "tauRe tauIm", "complex"],
  ["theta1Prime", "theta1_prime", "zRe zIm qRe qIm", "complex"],
  ["theta2Prime", "theta2_prime", "zRe zIm qRe qIm", "complex"],
  ["theta3Prime", "theta3_prime", "zRe zIm qRe qIm", "complex"],
  ["theta4Prime", "theta4_prime", "zRe zIm qRe qIm", "complex"],
  ["thetaTau", "theta_tau", "zRe zIm tauRe tauIm", "theta"],
  ["weierstrassZeta", "weierstrass_zeta", "zRe zIm tauRe tauIm", "complex"],
  ["weierstrassSigma", "weierstrass_sigma", "zRe zIm tauRe tauIm", "complex"],
];

// Curve functions: a 64-bit whole number is sent as two 32-bit halves, so every digit is kept.
// BigInt values are exact; a number is accepted only when it is a safe whole number.
const U64 = [0n, 2n ** 64n - 1n], I64 = [-(2n ** 63n), 2n ** 63n - 1n];

/** @param {unknown} v @param {string} name @param {readonly bigint[]} range @returns {bigint} */
function whole(v, name, range) {
  let n;
  if (typeof v === "bigint") n = v;
  else if (typeof v === "number" && Number.isSafeInteger(v)) n = BigInt(v);
  else {
    throw new EllipticModularError(1, "invalid_input", name,
      "a whole number is a BigInt, or a number below 2^53");
  }
  if (n < range[0] || n > range[1]) {
    throw new EllipticModularError(1, "invalid_input", name, "the whole number is out of range");
  }
  return n;
}

/** @param {number[]} out @param {unknown} v @param {string} name @param {readonly bigint[]} range */
function pushWhole(out, v, name, range) {
  const u = BigInt.asUintN(64, whole(v, name, range));
  out.push(Number(u >> 32n), Number(u & 0xffffffffn));
}

/** @param {number[]} out @param {unknown} pt @param {string} name */
function pushPoint(out, pt, name) {
  const point = /** @type {{infinity?: unknown, x?: unknown, y?: unknown} | null} */ (pt);
  if (point === null || typeof point !== "object") {
    throw new EllipticModularError(1, "invalid_input", name, "a point is an object with x and y, or infinity");
  }
  if (point.infinity === true) {
    out.push(1, 0, 0, 0, 0);
    return;
  }
  out.push(0);
  pushWhole(out, point.x, `${name}.x`, U64);
  pushWhole(out, point.y, `${name}.y`, U64);
}

/** @param {readonly number[]} v @param {number} i */
function u64At(v, i) { return (BigInt(v[i]) << 32n) | BigInt(v[i + 1]); }
/** @param {readonly number[]} v @param {number} i */
function i64At(v, i) { return BigInt.asIntN(64, u64At(v, i)); }
/** @param {readonly number[]} v @param {number} i */
function i128At(v, i) {
  return BigInt.asIntN(128, (u64At(v, i) << 64n) | u64At(v, i + 2));
}
/** @param {readonly number[]} v @returns {CurvePoint} */
function pointOf(v) {
  return Object.freeze(v[0] === 1 ? {infinity: true, x: 0n, y: 0n}
    : {infinity: false, x: u64At(v, 1), y: u64At(v, 3)});
}
/** @param {unknown} v @param {string} name @returns {number} */
function flag(v, name) {
  if (typeof v !== "boolean") throw new EllipticModularError(1, "invalid_input", name, "a flag is true or false");
  return v ? 1 : 0;
}
/** @param {unknown} v @param {string} name @returns {readonly unknown[]} */
function list(v, name) {
  if (!Array.isArray(v)) throw new EllipticModularError(1, "invalid_input", name, "a list is an array");
  return v;
}
/** @param {unknown} v @param {string} name @returns {number} */
function real(v, name) {
  if (typeof v !== "number") throw new EllipticModularError(1, "invalid_input", name, "a real value is a number");
  return v;
}
/** @param {readonly number[]} v @returns {LValue} */
function lValueOf(v) { return Object.freeze({value: v[0], tailBound: v[1]}); }

/** @typedef {(args: readonly unknown[], out: number[]) => void} Encoder */
/** @typedef {(v: readonly number[]) => unknown} Decoder */
/** @param {string} names @param {Encoder} encode @param {Decoder} decode */
const curve = (names, encode, decode) => ({names: names ? names.split(" ") : [], encode, decode});
/** @param {...[string, readonly bigint[]]} kinds @returns {Encoder} */
const whole64 = (...kinds) => (args, out) => kinds.forEach(([name, range], i) => pushWhole(out, args[i], name, range));
/** @param {number} at @returns {Decoder} */
const ab = (at) => at === 0 ? (v) => v[0] !== 0 : (v) => v;
const abp = /** @type {[string, readonly bigint[]][]} */ ([["a", I64], ["b", I64], ["p", U64]]);
/** @param {number} extra @param {string} name @returns {Encoder} */
const withPoints = (extra, name) => (args, out) => {
  abp.forEach(([n, range], i) => pushWhole(out, args[i], n, range));
  for (let i = 0; i < extra; i++) pushPoint(out, args[3 + i], i === 0 ? name : `${name}2`);
};
/** @type {Decoder} */
const word64 = (v) => u64At(v, 0);

// Member, module name, curve codec.
const CURVE_MEMBERS = /** @type {readonly (readonly [string, string, ReturnType<typeof curve>])[]} */ ([
  ["curveDiscriminant", "curve_discriminant", curve("a b", whole64(["a", I64], ["b", I64]), (v) => i128At(v, 0))],
  ["curveJInvariant", "curve_j_invariant", curve("a b", whole64(["a", I64], ["b", I64]), (v) => v[0])],
  ["curveJInvariantFraction", "curve_j_invariant_fraction",
    curve("a b", whole64(["a", I64], ["b", I64]), (v) => Object.freeze({num: i128At(v, 0), den: i128At(v, 4)}))],
  ["curveIsOnCurve", "curve_is_on_curve", curve("a b p pt", withPoints(1, "pt"), ab(0))],
  ["curveNeg", "curve_neg", curve("a b p pt", withPoints(1, "pt"), pointOf)],
  ["curveAdd", "curve_add", curve("a b p p1 p2", withPoints(2, "p1"), pointOf)],
  ["curveDouble", "curve_double", curve("a b p pt", withPoints(1, "pt"), pointOf)],
  ["curveScalarMul", "curve_scalar_mul", curve("a b p pt k", (args, out) => {
    withPoints(1, "pt")(args, out);
    pushWhole(out, args[4], "k", U64);
  }, pointOf)],
  ["curvePointCount", "curve_point_count", curve("a b p", whole64(...abp), word64)],
  ["curvePointCountLegendre", "curve_point_count_legendre", curve("a b p", whole64(...abp), word64)],
  ["curvePointCountBsgs", "curve_point_count_bsgs", curve("a b p", whole64(...abp), word64)],
  ["curvePointCountWorkLen", "curve_point_count_work_len", curve("p", whole64(["p", U64]), (v) => v[0])],
  ["curveIsPrime", "curve_is_prime", curve("n", whole64(["n", U64]), ab(0))],
  ["frobeniusTrace", "frobenius_trace", curve("p count", whole64(["p", U64], ["count", U64]), (v) => i64At(v, 0))],
  ["satoTateAngle", "sato_tate_angle", curve("aP p", whole64(["a_p", I64], ["p", U64]), (v) => v[0])],
  ["eulerFactor", "euler_factor", curve("aP p good s", (args, out) => {
    pushWhole(out, args[0], "a_p", I64);
    pushWhole(out, args[1], "p", U64);
    out.push(flag(args[2], "good"), real(args[3], "s"));
  }, (v) => v[0])],
  ["lCoefficients", "l_coefficients", curve("ap bad", (args, out) => {
    const ap = list(args[0], "ap"), bad = list(args[1], "bad");
    if (ap.length !== bad.length) {
      throw new EllipticModularError(1, "invalid_input", "bad", "ap and bad have the same length");
    }
    ap.forEach((v) => pushWhole(out, v, "ap", I64));
    bad.forEach((v) => out.push(flag(v, "bad")));
  }, (v) => Object.freeze(Array.from({length: v.length / 2}, (_, i) => i64At(v, 2 * i))))],
  ["lSeries", "l_series", curve("coeffs s", (args, out) => {
    out.push(real(args[1], "s"));
    list(args[0], "coeffs").forEach((v) => pushWhole(out, v, "coeffs", I64));
  }, lValueOf)],
  ["lValueAt1", "l_value_at_1", curve("coeffs conductor rootNumber", (args, out) => {
    pushWhole(out, args[1], "conductor", U64);
    out.push(real(args[2], "root_number"));
    list(args[0], "coeffs").forEach((v) => pushWhole(out, v, "coeffs", I64));
  }, lValueOf)],
]);

/** Names of the inputs of a member.
 * @param {string} argNames @returns {string[]}
 */
const splitNames = (argNames) => (argNames ? argNames.split(" ") : []);

/** An `Uncertain` object of the RiceMath uncertain library keeps correlations that this call
 * would lose, so it is an error.
 * @param {unknown} v
 */
function isUncertainObject(v) {
  if (typeof v !== "object" || v === null) return false;
  const o = /** @type {Record<string, unknown>} */ (v);
  return o.constructor?.name === "Uncertain" || typeof o.correlationWith === "function" ||
    typeof o.covariance === "function";
}

/** @param {unknown} v @param {string} name @returns {{value: number, stdDev: number}} */
function measured(v, name) {
  if (typeof v === "number") return {value: v, stdDev: 0};
  if (isUncertainObject(v)) {
    throw new EllipticModularError(100, "bad_call", name,
      "an Uncertain object loses its correlations: pass {value, stdDev} records, or use the gradient");
  }
  const r = /** @type {Record<string, unknown>} */ (v ?? {});
  if (typeof r.value !== "number") {
    throw new EllipticModularError(100, "bad_call", name, "argument is not a number or a {value, stdDev} record");
  }
  if (typeof r.stdDev !== "number") {
    throw new EllipticModularError(8, "bad_std_dev", "std_dev", "stdDev is missing or not a number");
  }
  return {value: r.value, stdDev: r.stdDev};
}

/** @param {readonly number[]} v @param {string} shape @returns {Result} */
function result(v, shape) {
  /** @param {number} i */
  const complex = (i) => Object.freeze({re: v[i], im: v[i + 1]});
  switch (shape) {
    case "real": return v[0];
    case "complex": return complex(0);
    case "triple": return Object.freeze({sn: v[0], cn: v[1], dn: v[2]});
    case "complexTriple": return Object.freeze({sn: complex(0), cn: complex(2), dn: complex(4)});
    case "reduced": return Object.freeze({tau: complex(0), a: v[2], b: v[3], c: v[4], d: v[5], eta_root: v[6]});
    case "theta": return Object.freeze([complex(0), complex(2), complex(4), complex(6)]);
    default: throw new EllipticModularError(100, "bad_call", "", "reserved function");
  }
}

/** Convert an exact signed-64 ratio with one round to nearest, ties to even.
 * @param {unknown} value @param {boolean} integer @returns {number}
 */
function ratioNumber(value, integer) {
  const fail = () => { throw new EllipticModularError(1, "invalid_input", "ratio", "expected signed 64-bit bigint parts, a nonzero denominator, and a whole value at most 2^53"); };
  const r = /** @type {{num?: unknown, den?: unknown} | null} */ (value);
  const num = typeof value === "bigint" ? value : !integer && r && typeof r === "object" ? r.num : undefined;
  const den = typeof value === "bigint" ? 1n : !integer && r && typeof r === "object" ? r.den : undefined;
  if (typeof num !== "bigint" || typeof den !== "bigint") return fail();
  if (num < I64[0] || num > I64[1] || den < I64[0] || den > I64[1] || den === 0n) return fail();
  const negative = (num < 0n) !== (den < 0n);
  let n = num < 0n ? -num : num, d = den < 0n ? -den : den;
  if (n % d === 0n && n / d > 2n ** 53n) return fail();
  if (n === 0n) return 0;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  if (shift >= 0) n <<= BigInt(shift);
  else d <<= BigInt(-shift);
  let q = n / d;
  const remainder = n % d;
  if (2n * remainder > d || (2n * remainder === d && q % 2n !== 0n)) q++;
  const out = Number(q) * 2 ** (exponent - 52);
  return negative ? -out : out;
}

/** Round floating result fields, preserving exact integer and boolean fields.
 * @param {any} value @returns {any}
 */
function froundResult(value) {
  if (typeof value === "number") return Math.fround(value);
  if (Array.isArray(value)) return Object.freeze(value.map(froundResult));
  if (value && typeof value === "object") return Object.freeze(Object.fromEntries(
    Object.entries(value).map(([k, v]) => [k, froundResult(v)])));
  return value;
}

/** File name of the module that the npm package ships next to this file. */
const PACKAGED_WASM = "elliptic-modular.wasm";

/** Read the packaged module: node:fs/promises for a file: URL, fetch otherwise.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the wrapper type-checks without Node type declarations.
    const fsName = "node:fs/promises", urlName = "node:url";
    const fs = /** @type {{readFile: (path: string) => Promise<ArrayBufferView>}} */ (await import(fsName));
    const nodeUrl = /** @type {{fileURLToPath: (url: URL) => string}} */ (await import(urlName));
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate supplied bytes or a compiled module without imports. With no argument, load the
 * elliptic-modular.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions}>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    ArrayBuffer.isView(source)
      ? Uint8Array.from(new Uint8Array(source.buffer, source.byteOffset, source.byteLength))
      : source);
  const instance = await WebAssembly.instantiate(module, {});
  const raw = instance.exports;
  const abi = /** @type {ABI} */ (/** @type {unknown} */ (raw));
  const decoder = new TextDecoder();
  // Each reader creates its view only after the export yielding its address has returned.
  /** @param {number} address @param {number} [limit] */
  function text(address, limit = Infinity) {
    const start = address >>> 0;
    const bytes = new Uint8Array(abi.memory.buffer);
    let end = start;
    while (end < bytes.length && end - start < limit && bytes[end] !== 0) end++;
    return decoder.decode(bytes.subarray(start, end));
  }
  const functionNames = Object.freeze(Array.from({length: abi.rm_elliptic_wasm_function_count()},
    (_, i) => text(abi.rm_elliptic_wasm_function_name(i))));
  const version = text(abi.rm_elliptic_wasm_version());
  /** @param {(n: number) => number} invoke @returns {Functions} */
  function precision(invoke) {
    /** @param {string} name @param {readonly number[]} args @returns {readonly number[]} */
    function call(name, args) {
      const number = functionNames.indexOf(name);
      if (number < 0) throw new EllipticModularError(100, "bad_call", "", "unknown function");
      if (args.length > 16777216 || !args.every(v => typeof v === "number")) {
        throw new EllipticModularError(100, "bad_call", "", "invalid argument list");
      }
      const address = abi.rm_elliptic_wasm_args(args.length) >>> 0;
      const input = new DataView(abi.memory.buffer);
      args.forEach((v, i) => input.setFloat64(address + i * 8, v, true));
      const status = invoke(number);
      if (status !== STATUS.OK) {
        const detail = abi.rm_elliptic_wasm_error_ptr() >>> 0;
        const field = text(detail + 48, 32);
        const reason = text(detail + 80, 128);
        const code = text(abi.rm_elliptic_wasm_status_name(status));
        throw new EllipticModularError(status, code, field, reason);
      }
      const pointer = abi.rm_elliptic_wasm_result_ptr() >>> 0;
      const length = abi.rm_elliptic_wasm_result_len();
      const view = new DataView(abi.memory.buffer);
      return Object.freeze(Array.from({length}, (_, i) => view.getFloat64(pointer + i * 8, true)));
    }
    /** Uncertain call: values, then standard deviations, then the optional correlation matrix.
     * @param {string} name @param {readonly number[]} args @returns {readonly number[]}
     */
    function propagate(name, args) {
      const number = functionNames.indexOf(name);
      if (!abi.rm_elliptic_wasm_propagate) throw new EllipticModularError(100, "bad_call", "", "module has no uncertain calls");
      const address = abi.rm_elliptic_wasm_args(args.length) >>> 0;
      const input = new DataView(abi.memory.buffer);
      args.forEach((v, i) => input.setFloat64(address + i * 8, v, true));
      const status = abi.rm_elliptic_wasm_propagate(number);
      if (status !== STATUS.OK) {
        const detail = abi.rm_elliptic_wasm_error_ptr() >>> 0;
        throw new EllipticModularError(status, text(abi.rm_elliptic_wasm_status_name(status)),
          text(detail + 48, 32), text(detail + 80, 128));
      }
      const pointer = abi.rm_elliptic_wasm_result_ptr() >>> 0;
      const length = abi.rm_elliptic_wasm_result_len();
      const view = new DataView(abi.memory.buffer);
      return Object.freeze(Array.from({length}, (_, i) => view.getFloat64(pointer + i * 8, true)));
    }
    /** @param {string} name @param {string[]} names @param {string} shape @param {readonly unknown[]} args */
    function uncertain(name, names, shape, args) {
      if (shape !== "real" && shape !== "triple") {
        throw new EllipticModularError(100, "bad_call", "", "not in scope: a Complex input has no uncertain form");
      }
      const items = args.map((a, i) => measured(a, names[i]));
      const raw = propagate(name, [...items.map(x => x.value), ...items.map(x => x.stdDev)]);
      const n = names.length, stride = 3 + n;
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      const outNames = shape === "real" ? ["value"] : ["sn", "cn", "dn"];
      /** @param {number} k @param {string} outName */
      const output = (k, outName) => {
        const base = k * stride, note = raw[base + 2];
        const position = (note >> 8) - 1;
        const which = position >= 0 && position < n ? names[position] : "";
        const gradient = Object.freeze(raw.slice(base + 3, base + stride));
        if ((note & 255) === 2) {
          const reason = text(abi.rm_elliptic_wasm_note_text?.(note) ?? 0);
          unavailable[outName] = which ? `${reason} (input ${which})` : reason;
          return Object.freeze({value: null, stdDev: null, gradient});
        }
        if ((note & 255) === 1) {
          const w = `near_limit: input ${which} is within 2 standard deviations of its limit`;
          if (!warnings.includes(w)) warnings.push(w);
        }
        return Object.freeze({value: raw[base], stdDev: raw[base + 1], gradient});
      };
      const outs = outNames.map((o, k) => output(k, o));
      for (const w of warnings) console.warn(w);
      const extra = {warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable)};
      if (shape === "real") return Object.freeze({...outs[0], ...extra});
      return Object.freeze({sn: outs[0], cn: outs[1], dn: outs[2], ...extra});
    }
    const functions = /** @type {Functions} */ (/** @type {unknown} */ ({call}));
    for (const [member, name, argNames, shape] of MEMBERS) {
      const names = splitNames(argNames);
      functions[member] = (...args) => {
        if (args.length !== names.length) throw new EllipticModularError(100, "bad_call", "", "wrong argument count");
        // The plain path first: a record is looked for only when an argument is not a number.
        if (args.some(a => typeof a !== "number")) return /** @type {Result} */ (uncertain(name, names, shape, args));
        return result(call(name, args), shape);
      };
    }
    for (const [member, name, codec] of CURVE_MEMBERS) {
      functions[member] = (...args) => {
        if (args.length !== codec.names.length) {
          throw new EllipticModularError(100, "bad_call", "", "wrong argument count");
        }
        /** @type {number[]} */
        const encoded = [];
        codec.encode(args, encoded);
        return codec.decode(call(name, encoded));
      };
    }
    return functions;
  }
  const f64 = precision(abi.rm_elliptic_wasm_call), f32 = precision(abi.rm_elliptic_wasm_call_f32);
  for (const functions of [f64, f32]) {
    for (const [member, base, form, reals, kind] of NUMBER_FORMS) {
      functions[member] = (...args) => {
        if (form === "F32") {
          const inputs = args.map((v, i) => reals.includes(i) ? Math.fround(real(v, "input")) : v);
          // Native f32 functions also round complex components at the module boundary.
          return froundResult((kind === "native" ? f32 : f64)[base](...inputs));
        }
        return f64[base](...args.map((v, i) => reals.includes(i) ? ratioNumber(v, form === "I64") : v));
      };
    }
  }
  return Object.freeze({version, exports: raw, functionNames,
    f64: Object.freeze(f64), f32: Object.freeze(f32)});
}
