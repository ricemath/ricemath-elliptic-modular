import type {NumberForms} from "./generated-number-forms.js";
export type {RatioInput} from "./generated-number-forms.js";

/** A measured number: value and standard deviation (same unit as the value). */
export type Measured = Readonly<{value: number; stdDev: number}>;
/** An input of an uncertain call: a plain number (exact) or a record. */
export type Input = number | Measured;
/** One uncertain output. `value` and `stdDev` are null when `unavailable` names the output. */
export type UncertainOut = Readonly<{value: number | null; stdDev: number | null; gradient: readonly number[]}>;
export type Diagnostics = Readonly<{warnings: readonly string[]; unavailable: Readonly<Record<string, string>>}>;
/** Result of an uncertain call with one output. Inputs count as independent. */
export type Uncertain = UncertainOut & Diagnostics;
/** Result of an uncertain call of sn, cn and dn. */
export type UncertainSnCnDn = Readonly<{sn: UncertainOut; cn: UncertainOut; dn: UncertainOut}> & Diagnostics;
/** Result fields follow the Rust and C structs; all returned objects are frozen. */
export type Complex = Readonly<{re: number; im: number}>;
export type SnCnDn = Readonly<{sn: number; cn: number; dn: number}>;
export type SnCnDnComplex = Readonly<{sn: Complex; cn: Complex; dn: Complex}>;
export type Reduced = Readonly<{tau: Complex; a: number; b: number; c: number; d: number; eta_root: number}>;
/** A 64-bit whole number is a BigInt, or a number that is a safe integer. */
export type WholeNumber = bigint | number;
export type CurvePoint = Readonly<{infinity: boolean; x: bigint; y: bigint}>;
/** A point input: `{infinity: true}` or `{x, y}`. */
export type CurvePointInput = Readonly<{infinity?: boolean; x?: WholeNumber; y?: WholeNumber}>;
export type Fraction = Readonly<{num: bigint; den: bigint}>;
export type LValue = Readonly<{value: number; tailBound: number}>;
export type ThetaValues = readonly [Complex, Complex, Complex, Complex];
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; UNSUPPORTED: 2; NO_VALUE: 3; NO_CONVERGENCE: 4;
  NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_CALL: 100;
}>;
export class EllipticModularError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
/** Complex inputs use consecutive real and imaginary scalar arguments. */
export interface Functions extends NumberForms {
  call(name: string, args: readonly number[]): readonly number[];
  ellipk(m: number): number;
  ellipk(m: Input): Uncertain;
  ellipe(m: number): number;
  ellipe(m: Input): Uncertain;
  nome(m: number): number;
  nome(m: Input): Uncertain;
  parameterFromNome(q: number): number;
  parameterFromNome(q: Input): Uncertain;
  jacobiSn(u: number, m: number): number;
  jacobiSn(u: Input, m: Input): Uncertain;
  jacobiCn(u: number, m: number): number;
  jacobiCn(u: Input, m: Input): Uncertain;
  jacobiDn(u: number, m: number): number;
  jacobiDn(u: Input, m: Input): Uncertain;
  jacobiAm(u: number, m: number): number;
  jacobiAm(u: Input, m: Input): Uncertain;
  jacobiSnCnDn(u: number, m: number): SnCnDn;
  jacobiSnCnDn(u: Input, m: Input): UncertainSnCnDn;
  jacobiSnComplex(zRe: number, zIm: number, m: number): Complex;
  jacobiCnComplex(zRe: number, zIm: number, m: number): Complex;
  jacobiDnComplex(zRe: number, zIm: number, m: number): Complex;
  jacobiSnCnDnComplex(zRe: number, zIm: number, m: number): SnCnDnComplex;
  theta1(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta2(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta3(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta4(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  dedekindEta(tauRe: number, tauIm: number): Complex;
  eisensteinE4(tauRe: number, tauIm: number): Complex;
  eisensteinE6(tauRe: number, tauIm: number): Complex;
  modularDiscriminant(tauRe: number, tauIm: number): Complex;
  kleinJ(tauRe: number, tauIm: number): Complex;
  weierstrassG2(tauRe: number, tauIm: number): Complex;
  weierstrassG3(tauRe: number, tauIm: number): Complex;
  weierstrassP(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
  weierstrassPPrime(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
  reduceTau(tauRe: number, tauIm: number): Reduced;
  automorphyFactor(): never;
  carlsonRf(x: number, y: number, z: number): number;
  carlsonRf(x: Input, y: Input, z: Input): Uncertain;
  carlsonRd(x: number, y: number, z: number): number;
  carlsonRd(x: Input, y: Input, z: Input): Uncertain;
  carlsonRc(x: number, y: number): number;
  carlsonRc(x: Input, y: Input): Uncertain;
  ellipf(phi: number, m: number): number;
  ellipf(phi: Input, m: Input): Uncertain;
  ellipeIncomplete(phi: number, m: number): number;
  ellipeIncomplete(phi: Input, m: Input): Uncertain;
  carlsonRj(x: number, y: number, z: number, p: number): number;
  carlsonRj(x: Input, y: Input, z: Input, p: Input): Uncertain;
  carlsonRg(x: number, y: number, z: number): number;
  carlsonRg(x: Input, y: Input, z: Input): Uncertain;
  ellippi(n: number, m: number): number;
  ellippi(n: Input, m: Input): Uncertain;
  ellippiIncomplete(n: number, phi: number, m: number): number;
  ellippiIncomplete(n: Input, phi: Input, m: Input): Uncertain;
  jacobiSnCnDnAnyM(u: number, m: number): SnCnDn;
  jacobiSnCnDnAnyM(u: Input, m: Input): UncertainSnCnDn;
  jacobiSnAnyM(u: number, m: number): number;
  jacobiSnAnyM(u: Input, m: Input): Uncertain;
  jacobiCnAnyM(u: number, m: number): number;
  jacobiCnAnyM(u: Input, m: Input): Uncertain;
  jacobiDnAnyM(u: number, m: number): number;
  jacobiDnAnyM(u: Input, m: Input): Uncertain;
  jacobiArcsn(x: number, m: number): number;
  jacobiArcsn(x: Input, m: Input): Uncertain;
  jacobiArccn(x: number, m: number): number;
  jacobiArccn(x: Input, m: Input): Uncertain;
  jacobiArcdn(x: number, m: number): number;
  jacobiArcdn(x: Input, m: Input): Uncertain;
  jacobiEpsilon(u: number, m: number): number;
  jacobiEpsilon(u: Input, m: Input): Uncertain;
  jacobiZeta(u: number, m: number): number;
  jacobiZeta(u: Input, m: Input): Uncertain;
  eisensteinE2(tauRe: number, tauIm: number): Complex;
  theta1Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta2Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta3Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta4Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  thetaTau(zRe: number, zIm: number, tauRe: number, tauIm: number): ThetaValues;
  weierstrassZeta(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
  weierstrassSigma(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
  curveDiscriminant(a: WholeNumber, b: WholeNumber): bigint;
  curveJInvariant(a: WholeNumber, b: WholeNumber): number;
  curveJInvariantFraction(a: WholeNumber, b: WholeNumber): Fraction;
  curveIsOnCurve(a: WholeNumber, b: WholeNumber, p: WholeNumber, pt: CurvePointInput): boolean;
  curveNeg(a: WholeNumber, b: WholeNumber, p: WholeNumber, pt: CurvePointInput): CurvePoint;
  curveAdd(a: WholeNumber, b: WholeNumber, p: WholeNumber, p1: CurvePointInput, p2: CurvePointInput): CurvePoint;
  curveDouble(a: WholeNumber, b: WholeNumber, p: WholeNumber, pt: CurvePointInput): CurvePoint;
  curveScalarMul(a: WholeNumber, b: WholeNumber, p: WholeNumber, pt: CurvePointInput, k: WholeNumber): CurvePoint;
  curvePointCount(a: WholeNumber, b: WholeNumber, p: WholeNumber): bigint;
  curvePointCountLegendre(a: WholeNumber, b: WholeNumber, p: WholeNumber): bigint;
  curvePointCountBsgs(a: WholeNumber, b: WholeNumber, p: WholeNumber): bigint;
  curvePointCountWorkLen(p: WholeNumber): number;
  curveIsPrime(n: WholeNumber): boolean;
  frobeniusTrace(p: WholeNumber, count: WholeNumber): bigint;
  satoTateAngle(aP: WholeNumber, p: WholeNumber): number;
  eulerFactor(aP: WholeNumber, p: WholeNumber, good: boolean, s: number): number;
  lCoefficients(ap: readonly WholeNumber[], bad: readonly boolean[]): readonly bigint[];
  lSeries(coeffs: readonly WholeNumber[], s: number): LValue;
  lValueAt1(coeffs: readonly WholeNumber[], conductor: WholeNumber, rootNumber: number): LValue;
}
export type LoadedModule = Readonly<{
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Readonly<Functions>;
  f32: Readonly<Functions>;
}>;
/** With no argument, loads the elliptic-modular.wasm file packaged next to the .js file. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<LoadedModule>;
