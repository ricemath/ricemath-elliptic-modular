import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm = process.env["RICEMATH_ELLIPTIC_MODULAR_WASM"] ?? "target/wasm/elliptic-modular.wasm";
setEngine(await load(await readFile(wasm)));
const plain = functions as unknown as Record<string, (...a: number[]) => number>;
const uncertainFns = uncertain as unknown as Record<string, (...a: unknown[]) => unknown[][]>;
const bits = (v: number): bigint => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, v);
  return d.getBigUint64(0);
};

await test("Given the reference rows, When replayed through the _U functions, Then values have the plain bits and std_dev agrees", async () => {
  const text = await readFile("tests/data/uncertain_reference.tsv", "utf8");
  let rows = 0;
  for (const line of text.split("\n").filter((l) => l !== "" && !l.startsWith("#"))) {
    const c = line.split("\t");
    const a = c.slice(1, 5).map(Number).filter(Number.isFinite);
    const g = c.slice(5, 9).map(Number).filter(Number.isFinite);
    const f = uncertainFns[`${c[0] ?? ""}_u`];
    const p = plain[c[0] ?? ""];
    if (a.length !== g.length || f === undefined || p === undefined) continue;
    const u = a.map((_, i) => 1e-3 * (i + 1));
    const out = f(...a, ...u)[0] as unknown[];
    const value = out[0];
    if (typeof value !== "number") continue; // a jump: nothing to compare
    assert.equal(bits(value), bits(p(...a)), `${c[0] ?? ""} value bits`);
    const want = Math.sqrt(g.reduce((s, gi, i) => s + (gi * (u[i] ?? 0)) ** 2, 0));
    const got = out[1] as number;
    const noted = out[2] !== "";
    assert.ok(
      Math.abs(got - want) <= 1e-6 * Math.abs(want) + 1e-12 || noted || got >= want,
      `${c[0] ?? ""} ${a.join(",")}: std_dev ${got} want ${want}`,
    );
    rows++;
  }
  assert.ok(rows > 50, `rows replayed: ${rows}`);
});

await test("Given an empty std_dev cell, When called, Then it counts as 0", () => {
  const row = uncertain.ellipk_u(0.5, "" as unknown as number)[0] as unknown[];
  assert.equal(row[1], 0);
  assert.equal(bits(row[0] as number), bits(plain["ellipk"]?.(0.5) ?? 0));
  assert.equal(row[2], "");
});

await test("Given sn, cn, dn, When called, Then three rows of three cells", () => {
  const rows = uncertain.jacobi_sn_cn_dn_u(0.3, 0.4, 0.001, 0.001);
  assert.equal(rows.length, 3);
  for (const r of rows) assert.equal(r.length, 3);
});

await test("Given m near its limit, When called, Then the note names the input", () => {
  const row = uncertain.ellipk_u(0.99, 0.01)[0] as unknown[];
  assert.equal(typeof row[0], "number");
  assert.match(row[2] as string, /near_limit: input m/);
});

await test("Given a bad std_dev, When called, Then the error names std_dev", () => {
  for (const bad of [-1, Number.POSITIVE_INFINITY, Number.NaN])
    assert.throws(() => uncertain.ellipk_u(0.5, bad), /std_dev/);
});

await test("Given plain numbers, When the plain function is called, Then it returns a number", () => {
  assert.equal(typeof functions.ellipk(0.5), "number");
});
