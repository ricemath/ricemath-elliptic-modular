/** Result fields follow the Rust and C structs; all returned objects are frozen. */
export type Complex = Readonly<{re: number; im: number}>;
export type SnCnDn = Readonly<{sn: number; cn: number; dn: number}>;
export type SnCnDnComplex = Readonly<{sn: Complex; cn: Complex; dn: Complex}>;
export type Reduced = Readonly<{tau: Complex; a: number; b: number; c: number; d: number; eta_root: number}>;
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
export interface Functions {
  call(name: string, args: readonly number[]): readonly number[];
  ellipk(m: number): number;
  ellipe(m: number): number;
  nome(m: number): number;
  parameterFromNome(q: number): number;
  jacobiSn(u: number, m: number): number;
  jacobiCn(u: number, m: number): number;
  jacobiDn(u: number, m: number): number;
  jacobiAm(u: number, m: number): number;
  jacobiSnCnDn(u: number, m: number): SnCnDn;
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
  carlsonRd(x: number, y: number, z: number): number;
  carlsonRc(x: number, y: number): number;
  ellipf(phi: number, m: number): number;
  ellipeIncomplete(phi: number, m: number): number;
  carlsonRj(x: number, y: number, z: number, p: number): number;
  carlsonRg(x: number, y: number, z: number): number;
  ellippi(n: number, m: number): number;
  ellippiIncomplete(n: number, phi: number, m: number): number;
  jacobiSnCnDnAnyM(u: number, m: number): SnCnDn;
  jacobiSnAnyM(u: number, m: number): number;
  jacobiCnAnyM(u: number, m: number): number;
  jacobiDnAnyM(u: number, m: number): number;
  jacobiArcsn(x: number, m: number): number;
  jacobiArccn(x: number, m: number): number;
  jacobiArcdn(x: number, m: number): number;
  jacobiEpsilon(u: number, m: number): number;
  jacobiZeta(u: number, m: number): number;
  eisensteinE2(tauRe: number, tauIm: number): Complex;
  theta1Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta2Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta3Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  theta4Prime(zRe: number, zIm: number, qRe: number, qIm: number): Complex;
  thetaTau(zRe: number, zIm: number, tauRe: number, tauIm: number): ThetaValues;
  weierstrassZeta(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
  weierstrassSigma(zRe: number, zIm: number, tauRe: number, tauIm: number): Complex;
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
