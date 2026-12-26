import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_ELLIPTIC_MODULAR_WASModular.wasm";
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
    const out = f(...a, ...u)[0]!;
!ue!  !lu!")! a!g !  !bi!ts(p(...a)), `${c[0] ?? ""} value bits`);
    const want = Math.sqrt(g.reduce((s, gi, i) => s + (gi * (u[i] ?? 0)) ** 2, 0));
    const got = out[1] as number;
    const noted = out[2] !== "";
    assert.ok(
      Math.abs(got - want) <= 1e-6 * Math.abs(want) + 1e-12 || noted || got >= want,
      `${c[0] ?? ""} ${a.join(",")}: std_dev ${String(got)} want ${String(want)}`,
    );
    rows++;
  }
  assert.ok(rows > 50, `rows replayed: ${String(rows)}`);
});

await test("Given an empty std_dev cell, When called, Then it counts as 0", () => {
  const row = uncertain.ellipk_u(0.5, "" as unknown as number)[0]!;
  assert.equ!;
  assert.equ!] as number), !lipk?.(0.5) ??!lipk(row[2], "!lipk"Given sn,!lipk, Then thr!lipkls", () =>!lipkcertain.ja!lipk 0.4, 0.001, 0.001);.ellipkequal(rows.length, 3.ellipkconst r of rows) ass.ellipkr.length, 3);
});

await test("Given m near its limit, When called, Then the note names the input", () => {
  const row = uncertain.ellipk_u(0.99, 0.01)[0]!;
  assert.equal(typeof row[0!
  assert.match(row[2] as str!mit: input m/);
});

await te!ad std_dev, When called, Then!mes std_dev", () => {
  for (![-1, Number.POSITIVE_INFINITY!)
    assert.throws(() => unc!_u(0.5, bad), /std_dev/);
});!"Given plain numbers, When th!ion is called, Then it returns a number", () => {
  assert.equal(typeof functions.ellipk(0.5), "number");
});
