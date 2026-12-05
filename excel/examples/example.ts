import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { dedekind_eta, ellipk, jacobi_sn_cn_dn, nome, theta3 } from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));
setErrorFactory((code, message): Error => {
  const error = new Error(message);
  error.name = code;
  return error;
});

function cell(fn: () => number | number[][]): string {
  try {
    const result = fn();
    if (typeof result === "number") return result.toPrecision(12);
    return result
      .map((row: number[]): string =>
        row.map((value: number): string => value.toPrecision(12)).join("  "),
      )
      .join("; ");
  } catch (error) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    return `${error.name} (${error.message})`;
  }
}

const rows: readonly [string, () => number | number[][]][] = [
  ["=ELLIPTIC.ELLIPK(0.5)", (): number => ellipk(0.5)],
  ["=ELLIPTIC.NOME(0.5)", (): number => nome(0.5)],
  ["=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)", (): number[][] => jacobi_sn_cn_dn(0.3, 0.5)],
  ["=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)", (): number[][] => theta3(0.3, -0.2, 0.1, 0)],
  ["=ELLIPTIC.DEDEKIND_ETA(0,1)", (): number[][] => dedekind_eta(0, 1)],
  ["=ELLIPTIC.ELLIPK(2)", (): number => ellipk(2)],
  ["=ELLIPTIC.THETA3(0,0,0.7,0)", (): number[][] => theta3(0, 0, 0.7, 0)],
];
console.log(`${"Formula".padEnd(38)} | Cells (left to right; error hover message)`);
for (const [formula, fn] of rows) console.log(`${formula.padEnd(38)} | ${cell(fn)}`);
