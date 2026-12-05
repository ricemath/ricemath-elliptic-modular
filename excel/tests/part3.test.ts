import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const groups = [
  ["reduce_tau", [0, 1], [1.25, 0.3]],
  ["dedekind_eta eisenstein_e2", [0, 1], [0.25, 0.7]],
  ["nome parameter_from_nome", [0], [1]],
  [
    "theta1 theta2 theta3 theta4 theta1_prime theta2_prime theta3_prime theta4_prime",
    [0, 0, 0, 0],
    [0.3, -0.2, -0.2, 0.1],
  ],
  ["theta_tau", [0, 0, 0, 1], [0.3, -0.2, 1.25, 0.2]],
  [
    "eisenstein_e4 eisenstein_e6 modular_discriminant klein_j weierstrass_g2 weierstrass_g3",
    [0, 1],
    [0.25, 0.7],
  ],
  [
    "weierstrass_p weierstrass_p_prime weierstrass_zeta weierstrass_sigma",
    [0.2, 0, 0, 1],
    [0.3, -0.2, 0.25, 0.7],
  ],
] as const;
const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;
function flatten(value: unknown): number[] {
  if (typeof value === "number") return [value];
  if (Array.isArray(value)) return value.flatMap(flatten);
  assert.ok(value !== null && typeof value === "object");
  return Object.values(value).flatMap(flatten);
}
await test("Given part 3, When exported, Then all 24 functions exist", (): void => {
  const names = groups.flatMap(([names]) => names.split(" "));
  assert.equal(names.length, 24);
  for (const name of names) assert.equal(typeof bound[name], "function", name);
});
await test("Given two valid inputs per function, When called, Then wrapper bits and field order match", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_ELLIPTIC_MODULAR_WASM;
  assert.ok(wasm);
  const mod = await load(await readFile(wasm));
  setEngine(mod);
  const members = mod.f64 as unknown as Readonly<Record<string, (...args: number[]) => unknown>>;
  for (const [names, ...inputs] of groups) {
    for (const name of names.split(" ")) {
      const fn = bound[name];
      assert.ok(fn, name);
      const member =
        members[name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase())];
      assert.ok(member, name);
      for (const args of inputs) {
        const result = fn(...args);
        assert.deepEqual(flatten(result).map(bits), flatten(member(...args)).map(bits), name);
        if (Array.isArray(result)) assert.equal(result.length, 1, name);
      }
    }
  }
});
await test("Given an error in each module, When called, Then Excel errors identify the input", (): void => {
  for (const [name, args, code, field] of [
    ["reduce_tau", [0, 0], "#NUM!", "tau"],
    ["dedekind_eta", [0, -1], "#NUM!", "tau"],
    ["nome", [-1], "#NUM!", "m"],
    ["theta1", [0, 0, 0.7, 0], "#VALUE!", "q"],
    ["klein_j", [0, 0], "#NUM!", "tau"],
  ] as const) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws(
      () => fn(...args),
      (error: unknown): boolean =>
        error instanceof Error && error.name === code && error.message.includes(`input ${field}:`),
      name,
    );
  }
});
