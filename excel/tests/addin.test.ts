import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "elliptic-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync<string>> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
test("Given JSDoc, metadata is current and contains 53 functions", () => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; result: { dimensionality: string } }[];
  };
  assert.equal(metadata.functions.length, 53);
  assert.equal(metadata.functions.find((f) => f.id === "ELLIPK")?.result.dimensionality, "scalar");
  assert.equal(
    metadata.functions.find((f) => f.id === "REDUCE_TAU")?.result.dimensionality,
    "matrix",
  );
});
test("Given changed or incomplete JSDoc, check fails naming the function", () => {
  const dir = sandbox();
  const path = join(dir, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  for (const replacement of ["@param m Changed parameter.", "@param m", "@param m "]) {
    writeFileSync(path, original.replace(/@param m[^\n]*/, replacement));
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /ELLIPK/);
  }
  writeFileSync(path, original.replace("Complete elliptic integral of the first kind K(m).", ""));
  assert.match(run(dir, "functions-json").stderr, /ELLIPK/);
});
test("Given a manifest, wrong namespace, missing resource and malformed XML fail", () => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  const path = join(dir, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  for (const [from, to] of [
    ["ELLIPTIC", "WRONG"],
    ["functions.html", "missing.html"],
    ["</Id>", "</Bad>"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    writeFileSync(path, original.replace(from, to));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
test("Given Office readiness, registration associates exactly the metadata IDs", async () => {
  const callbacks: (() => Promise<void>)[] = [];
  const globals = globalThis as typeof globalThis & {
    Office?: unknown;
    CustomFunctions?: unknown;
  };
  globals.Office = {
    onReady: (callback: () => Promise<void>): void => {
      callbacks.push(callback);
    },
  };
  const associated: string[] = [];
  globals.CustomFunctions = {
    associate: (id: string): void => {
      associated.push(id);
    },
    Error,
    ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
  };
  const previousFetch = globalThis.fetch;
  globalThis.fetch = (): Promise<Response> =>
    Promise.resolve(
      new Response(
        readFileSync(
          process.env.RICEMATH_ELLIPTIC_MODULAR_WASM ??
            new URL("../../target/wasm/elliptic-modular.wasm", import.meta.url),
        ),
      ),
    );
  await import("../src/register.ts");
  const { registrations } = await import("../src/register.ts");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.deepEqual(Object.keys(registrations).sort(), metadata.functions.map((f) => f.id).sort());
  assert.equal(callbacks.length, 1);
  try {
    await callbacks[0]?.();
    assert.deepEqual(associated.sort(), Object.keys(registrations).sort());
    assert.equal(registrations.ELLIPK(0), Math.PI / 2);
    assert.throws(() => registrations.ELLIPK(2), /#NUM!/);
  } finally {
    globalThis.fetch = previousFetch;
  }
  delete globals.Office;
  delete globals.CustomFunctions;
});
