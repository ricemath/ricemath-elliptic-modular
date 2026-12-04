import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { EllipticModularError, load, STATUS } from "../../wasm/js/elliptic-modular.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { carlson_rd, carlson_rf, ellipe, ellipk } from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_ELLIPTIC_MODULAR_WASM;

async function loadModule(): Promise<Awaited<ReturnType<typeof load>>> {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_ELLIPTIC_MODULAR_WASM is not set");
  return load(await readFile(wasmPath));
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

const mod = await loadModule();
setEngine(mod);

await test("each function equals the wrapper member bit for bit", (): void => {
  const same = (a: number, b: number): void => {
    assert.ok(Object.is(a, b), `${String(a)} is not ${String(b)}`);
  };
  same(ellipk(0.3), mod.f64.ellipk(0.3));
  same(ellipk(-2.5), mod.f64.ellipk(-2.5));
  same(ellipe(0.7), mod.f64.ellipe(0.7));
  same(ellipe(1), mod.f64.ellipe(1));
  same(carlson_rf(1, 2, 3), mod.f64.carlsonRf(1, 2, 3));
  same(carlson_rf(0, 1, 2), mod.f64.carlsonRf(0, 1, 2));
  same(carlson_rd(1, 2, 3), mod.f64.carlsonRd(1, 2, 3));
  same(carlson_rd(0, 2, 3), mod.f64.carlsonRd(0, 2, 3));
});

await test("invalid input throws #NUM! naming the input", (): void => {
  const check = (fn: () => number, name: string): void => {
    assert.throws(fn, (error: unknown): boolean => {
      return error instanceof Error && error.name === "#NUM!" && error.message.includes(name);
    });
  };
  check(() => ellipk(2), "m");
  check(() => ellipe(Number.NaN), "m");
  check(() => carlson_rf(-1, 1, 1), "x");
  check(() => carlson_rd(1, 1, 0), "z");
});

await test("no value maps to #NUM!", (): void => {
  assert.throws(
    () => ellipk(1),
    (error: unknown): boolean => error instanceof Error && error.name === "#NUM!",
  );
});

await test("other wrapper errors map to #VALUE! and ordinary exceptions pass through", (): void => {
  for (const status of [STATUS.UNSUPPORTED, STATUS.NO_CONVERGENCE, STATUS.BAD_CALL]) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new EllipticModularError(status, "other", "q", "reason");
        }),
      (error: unknown): boolean =>
        error instanceof Error && error.name === "#VALUE!" && error.message.includes("q"),
    );
  }
  const failure = new Error("unexpected failure");
  assert.throws(
    (): never =>
      call((): never => {
        throw failure;
      }),
    (error: unknown): boolean => error === failure,
  );
});
