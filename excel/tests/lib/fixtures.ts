import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}

export function numbers(field: string): number[] | null {
  if (field === "-") return null;
  return field.split(",").map((hex): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export async function fixtures(): Promise<Map<string, string[]>> {
  const rows = new Map<string, string[]>();
  const tables =
    "reduce values e2 incomplete third_kind jacobi_any_m jacobi_inverse theta_prime theta_tau weierstrass weierstrass_zeta".split(
      " ",
    );
  for (const table of tables) {
    for (const suffix of ["", "_f32"]) {
      const folder = table === "reduce" || table === "values" ? "fixtures" : "data";
      const url = new URL(`../../../tests/${folder}/${table}${suffix}.tsv`, import.meta.url);
      const text = await readFile(url, "utf8");
      text.split(/\r?\n/).forEach((line, i): void => {
        if (line !== "" && !line.startsWith("#")) {
          rows.set(`${table}${suffix}:${String(i + 1)}`, line.split("\t"));
        }
      });
    }
  }
  return rows;
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_ELLIPTIC_MODULAR_RESULTS;
  assert.ok(path, "RICEMATH_ELLIPTIC_MODULAR_RESULTS is not set");
  const text = await readFile(path, "utf8");
  const rows = text.split(/\r?\n/).filter((line) => line.startsWith("R\t"));
  assert.ok(rows.length > 0, "results file has no R lines");
  return rows.map((line) => line.split("\t")).filter((row) => row[1] === "f64");
}
