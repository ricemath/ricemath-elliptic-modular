/** Plain WebAssembly adapter; all numerical results come from the module.
 * @typedef {Readonly<{re: number, im: number}>} Complex
 * @typedef {Readonly<{sn: number, cn: number, dn: number}>} SnCnDn
 * @typedef {Readonly<{sn: Complex, cn: Complex, dn: Complex}>} SnCnDnComplex
 * @typedef {Readonly<{tau: Complex, a: number, b: number, c: number, d: number, eta_root: number}>} Reduced
 * @typedef {number | Complex | SnCnDn | SnCnDnComplex | Reduced | readonly Complex[]} Result
 * @typedef {((...args: number[]) => Result)} Member
 * @typedef {{call: (name: string, args: readonly number[]) => readonly number[]} & Record<string, Member>} Functions
 * @typedef {{memory: WebAssembly.Memory, rm_elliptic_wasm_args: (n: number) => number,
 * rm_elliptic_wasm_call: (n: number) => number, rm_elliptic_wasm_call_f32: (n: number) => number,
 * rm_elliptic_wasm_result_ptr: () => number, rm_elliptic_wasm_result_len: () => number,
 * rm_elliptic_wasm_error_ptr: () => number, rm_elliptic_wasm_function_count: () => number,
 * rm_elliptic_wasm_function_name: (n: number) => number,
 * rm_elliptic_wasm_status_name: (n: number) => number, rm_elliptic_wasm_version: () => number,
 * rm_elliptic_wasm_propagate?: (n: number) => number, rm_elliptic_wasm_note_text?: (n: number) => number}} ABI
 */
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
    return Object.freeze(functions);
  }
  return Object.freeze({version, exports: raw, functionNames,
    f64: precision(abi.rm_elliptic_wasm_call), f32: precision(abi.rm_elliptic_wasm_call_f32)});
}
