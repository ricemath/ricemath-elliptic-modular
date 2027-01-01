import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
const added = `carlson_rc ellipf ellipe_incomplete carlson_rj carlson_rg ellippi ellippi_incomplete
jacobi_sn_cn_dn jacobi_sn jacobi_cn jacobi_dn jacobi_sn_cn_dn_any_m jacobi_sn_any_m
jacobi_cn_any_m jacobi_dn_any_m jacobi_am jacobi_arcsn jacobi_arccn jacobi_arcdn
jacobi_epsilon jacobi_zeta jacobi_sn_cn_dn_complex jacobi_sn_complex jacobi_cn_complex
jacobi_dn_complex`.split(/\s+/);
const bound: Readonly<Record<string, (...args: never[]) => unknown>> = functions;
function requireBindings(members: readonly string[], bindings: typeof bound): void {
  for (const member of members) {
    if (member === "call" || member === "automorphyFactor") continue;
    // Office.js cells cannot carry bigint ratio records; F32 has no separate worksheet precision type.
    const base = member.replace(/(F32|Ratio|I64)$/, "");
    const name = base
      .replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`)
      .replace("at1", "at_1");
    assert.equal(typeof bindings[name], "function", `missing custom function: ${member}`);
  }
}
await test("Given a missing binding, When coverage is checked, Then the member is named", (): void => {
  assert.throws(() => {
    requireBindings(["dedekindEta"], {});
  }, /missing custom function: dedekindEta/);
  assert.throws(() => {
    requireBindings(["unknownRatio"], {});
  }, /missing custom function: unknownRatio/);
});
await test("Given exported functions, When help is read, Then each has exactly one custom function ID", async (): Promise<void> => {
  const text = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const declarations = [...text.matchAll(/@customfunction (\w+)[\s\S]*?export function (\w+)\(/g)];
  assert.equal(declarations.length, Object.keys(bound).length);
  for (const name of Object.keys(bound)) {
    assert.equal(
      declarations.filter((match) => match[1] === name.toUpperCase() && match[2] === name).length,
      1,
      name,
    );
  }
});
await test("Given the new bindings, When exported, Then all 25 custom functions exist", (): void => {
  for (const name of added) assert.equal(typeof bound[name], "function", name);
});
await test("Given native results, When replayed, Then bound f64 values and errors match", async (): Promise<void> => {
  const rows = await results();
  const source = await fixtures();
  const wasm = process.env.RICEMATH_ELLIPTIC_MODULAR_WASM;
  assert.ok(wasm, "RICEMATH_ELLIPTIC_MODULAR_WASM is not set");
  const mod = await load(await readFile(wasm));
  setEngine(mod);
  const seen = new Set<string>();
  requireBindings(Object.keys(mod.f64), bound);
  let replayed = 0;
  for (const row of rows) {
    const [, , id, caseId, input, output, status, field] = row;
    assert.ok(id && caseId && input && output && status && field);
    assert.ok(source.has(caseId), caseId);
    const name = mod.functionNames[Number(id)];
    assert.ok(name, `unknown function ${id}`);
    const fn = bound[name];
    assert.ok(fn, `missing custom function: ${name}`);
    const args = numbers(input);
    assert.ok(args !== null, caseId);
    const label = `${name} ${caseId}`;
    if (Number(status) === 0) {
      const expected = numbers(output);
      assert.ok(expected !== null, label);
      const result = fn(...(args as never[])) as number | number[][];
      const actual = typeof result === "number" ? [result] : result.flat();
      assert.deepEqual(actual.map(bits), expected.map(bits), label);
      if (Array.isArray(result)) assert.equal(result.length, 1, label);
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...(args as never[])),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.name === code &&
          (field === "-" || error.message.includes(`input ${field}:`)),
        label,
      );
    }
    seen.add(name);
    replayed++;
  }
  // The curve functions (function numbers 54 on) are replayed by curve.test.ts on tests/data/curve.tsv.
  const curve = new Set(mod.functionNames.slice(54));
  for (const name of Object.keys(bound)) {
    if (curve.has(name) || name.endsWith("_tail_bound")) continue;
    assert.ok(seen.has(name), `no replay: ${name}`);
  }
  assert.equal(replayed, rows.length);
  console.log(`Excel replay: ${String(replayed)} f64 R lines; every callable member bound`);
});
await test("Given absent bit fields, When decoded, Then dash is none and signed zero survives", (): void => {
  assert.equal(numbers("-"), null);
  assert.deepEqual(numbers("8000000000000000,0000000000000000"), [-0, 0]);
});
