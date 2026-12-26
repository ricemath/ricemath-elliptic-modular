import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

// Given tests/data/curve.tsv (read in place), when the Excel curve functions run on its rows,
// then they match it with the tolerances of go/curve_test.go, and each refuses one invalid input.
const wasm = process.env.RICEMATH_ELLIPTIC_MODULAR_WASM;
assert.ok(wasm, "RICEMATH_ELLIPTIC_MODULAR_WASM is not set");
setEngine(await load(await readFile(wasm)));
setErrorFactory((code, message): Error => {
  const error = new Error(message);
  error.name = code;
  return error;
});
const rows: Record<string, string[][]> = {};
for (const line of readFileSync(
  new URL("../../tests/data/curve.tsv", import.meta.url),
  "utf8",
).split("\n")) {
  if (line === "" || line.startsWith("#")) continue;
  const cells = line.split("\t");
  (rows[cells[0] ?? ""] ??= []).push(cells);
}
const rowsOf = (key: string): string[][] => rows[key] ?? [];
const at = (r: string[], i: number): string => r[i] ?? "";
const near = (got: number, want: number, tol: number, what: string): void => {
  assert.ok(Math.abs(got - want) <= tol, `${what}: ${String(got)}`);
};
const refuses = (run: () => unknown, code: string): void => {
  assert.throws(run, (e: Error): boolean => e.name === code, code);
};

await test("Given the reference rows, when Excel counts and does point arithmetic, then it matches", (): void => {
  for (const r of rowsOf("curve")) {
    assert.equal(fn.curve_discriminant(at(r, 1), at(r, 2)), at(r, 3));
    assert.deepEqual(fn.curve_j_invariant_fraction(at(r, 1), at(r, 2)), [[at(r, 4), at(r, 5)]]);
  }
  near(fn.curve_j_invariant("-16", "16"), 110592 / 37, 1e-9, "j");
  for (const r of rowsOf("count")) {
    const [a, b, p, n] = [at(r, 1), at(r, 2), at(r, 3), at(r, 4)];
    assert.equal(fn.curve_point_count(a, b, p), n);
    if (Number(p) <= 2000) assert.equal(fn.curve_point_count_legendre(a, b, p), n);
    if (Number(p) >= 101) assert.equal(fn.curve_point_count_bsgs(a, b, p), n);
  }
  for (const r of rowsOf("trace")) {
    const [a, b] = at(r, 1) === "37a1" ? ["-16", "16"] : ["-13392", "-1080432"];
    const count = fn.curve_point_count(a, b, at(r, 2));
    assert.equal(fn.frobenius_trace(at(r, 2), count), at(r, 3));
  }
  for (const r of rowsOf("mul")) {
    const [a, b, p] = [at(r, 1), at(r, 2), at(r, 3)];
    const pt = `${at(r, 4)} ${at(r, 5)}`;
    const got = fn.curve_scalar_mul(a, b, p, pt, at(r, 6));
    assert.equal(got, at(r, 7) === "inf" ? "inf" : `${at(r, 7)} ${at(r, 8)}`);
    assert.equal(fn.curve_is_on_curve(a, b, p, got), true);
    assert.equal(fn.curve_add(a, b, p, got, fn.curve_neg(a, b, p, got)), "inf");
    assert.equal(fn.curve_double(a, b, p, pt), fn.curve_add(a, b, p, pt, pt));
  }
  for (const r of rowsOf("big")) {
    const [a, b, p] = [at(r, 1), at(r, 2), at(r, 3)];
    const n = fn.curve_point_count(a, b, p);
    const pt = `${at(r, 4)} ${at(r, 5)}`;
    assert.equal(fn.curve_scalar_mul(a, b, p, pt, n), "inf");
  }
  assert.equal(fn.curve_is_prime("4611686018427387847"), true);
  assert.equal(fn.curve_is_prime("2305843009213693952"), false);
  assert.ok(fn.curve_point_count_work_len("4611686018427387847") > 0);
});

await test("Given the series rows, when Excel computes them, then they match", (): void => {
  for (const r of rowsOf("angle")) {
    near(fn.sato_tate_angle(at(r, 1), at(r, 2)), Number(at(r, 3)), 4e-16 * 3.2, r.join(" "));
  }
  for (const r of rowsOf("euler")) {
    const want = Number(at(r, 5));
    const got = fn.euler_factor(at(r, 1), at(r, 2), at(r, 3) === "1", Number(at(r, 4)));
    near(got, want, 1e-14 * Math.abs(want), r.join(" "));
  }
  const want = rowsOf("coef11a1").map((r) => at(r, 2));
  const bad = want.map((_, i) => [i === 10 ? 1 : 0]);
  assert.deepEqual(
    fn.l_coefficients([want], bad),
    want.map((c) => [c]),
  );
  assert.deepEqual(
    fn.l_coefficients([[want.join(" ")]], bad),
    want.map((c) => [c]),
  );
  for (const r of rowsOf("lseries")) {
    const [s, w] = [Number(at(r, 1)), Number(at(r, 3))];
    near(fn.l_series([want], s), w, 1e-15 * Math.max(Math.abs(w), 1) * 4, r.join(" "));
    if (s > 11 / 6) assert.ok(fn.l_series_tail_bound([want], s) >= 0);
    else refuses(() => fn.l_series_tail_bound([want], s), "#N/A");
  }
  const lv = rowsOf("lvalue11a1")[0] ?? [];
  const root = Number(at(lv, 2));
  near(fn.l_value_at_1([want], at(lv, 1), root), Number(at(lv, 4)), 1e-15, "L(E,1)");
  assert.ok(fn.l_value_at_1_tail_bound([want], at(lv, 1), root) < 1e-15);
});

await test("Given an invalid input, when each curve function runs, then Excel shows an error", (): void => {
  refuses(() => fn.curve_discriminant("0", "0"), "#NUM!");
  refuses(() => fn.curve_j_invariant("0", "0"), "#NUM!");
  refuses(() => fn.curve_j_invariant_fraction("0", "0"), "#NUM!");
  refuses(() => fn.curve_is_on_curve("-16", "16", "15", "inf"), "#NUM!");
  refuses(() => fn.curve_neg("-16", "16", "15", "inf"), "#NUM!");
  refuses(() => fn.curve_add("-16", "16", "15", "inf", "inf"), "#NUM!");
  refuses(() => fn.curve_double("-16", "16", "15", "inf"), "#NUM!");
  refuses(() => fn.curve_scalar_mul("-16", "16", "15", "inf", "2"), "#NUM!");
  refuses(() => fn.curve_point_count("-16", "16", "15"), "#NUM!");
  refuses(() => fn.curve_point_count_legendre("-16", "16", "15"), "#NUM!");
  refuses(() => fn.curve_point_count_bsgs("-16", "16", "15"), "#NUM!");
  refuses(() => fn.curve_point_count_work_len("18446744073709551616"), "#NUM!");
  refuses(() => fn.curve_is_prime("-1"), "#NUM!");
  refuses(() => fn.frobenius_trace("5", "100"), "#NUM!");
  refuses(() => fn.sato_tate_angle("5", "5"), "#NUM!");
  refuses(() => fn.euler_factor("9", "5", true, 1), "#NUM!");
  refuses(() => fn.l_coefficients([["1", "2"]], [[0]]), "#NUM!");
  refuses(() => fn.l_series([["1"]], 1.5), "#NUM!");
  refuses(() => fn.l_series_tail_bound([["1"]], 1.5), "#NUM!");
  refuses(() => fn.l_value_at_1([["1"]], "11", 2), "#NUM!");
  refuses(() => fn.l_value_at_1_tail_bound([["1"]], "11", 2), "#NUM!");
  refuses(() => fn.curve_discriminant("1.5", "1"), "#VALUE!");
  refuses(() => fn.curve_neg("-16", "16", "101", "1"), "#VALUE!");
});
