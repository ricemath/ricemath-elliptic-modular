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
const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;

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
  const unbound = new Map<string, number>();
  let replayed = 0;
  for (const row of rows) {
    const [, , id, caseId, input, output, status, field] = row;
    assert.ok(id && caseId && input && output && status && field);
    assert.ok(source.has(caseId), caseId);
    const name = mod.functionNames[Number(id)];
    assert.ok(name, `unknown function ${id}`);
    const fn = bound[name];
    if (fn === undefined) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const args = numbers(input);
    assert.ok(args !== null, caseId);
    const label = `${name} ${caseId}`;
    if (Number(status) === 0) {
      const expected = numbers(output);
      assert.ok(expected !== null, label);
      const result = fn(...args);
      const actual = typeof result === "number" ? [result] : result.flat();
      assert.deepEqual(actual.map(bits), expected.map(bits), label);
      if (Array.isArray(result)) assert.equal(result.length, 1, label);
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...args),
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
  for (const name of Object.keys(bound)) assert.ok(seen.has(name), `no replay: ${name}`);
  console.log(
    `Excel replay: ${String(replayed)} bound f64 R lines; ${String(rows.length - replayed)} unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given absent bit fields, When decoded, Then dash is none and signed zero survives", (): void => {
  assert.equal(numbers("-"), null);
  assert.deepEqual(numbers("8000000000000000,0000000000000000"), [-0, 0]);
});
