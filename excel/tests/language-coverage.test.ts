import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

await test("Given the Excel wasm boundary, When coverage is checked, Then all three ABI limitations have technical reasons", async (): Promise<void> => {
  const read = (path: string): Promise<string> =>
    readFile(new URL(`../../${path}`, import.meta.url), "utf8");
  const [coverage, readme, wrapper, types, abi] = await Promise.all([
    read("docs/language-coverage.md"),
    read("excel/README.md"),
    read("wasm/js/elliptic-modular.js"),
    read("wasm/js/elliptic-modular.d.ts"),
    read("wasm/src/lib.rs"),
  ]);
  for (const name of ["automorphy_factor", "reduce_max_steps", "theta_q_max"]) {
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} |`));
    assert.ok(row, `no technical reason for ${name}`);
    assert.match(row, /WebAssembly/);
    assert.ok(readme.includes(`\`${name}\``), `no Excel documentation for ${name}`);
  }
  assert.match(wrapper, /\["automorphyFactor", "automorphy_factor", "", "reserved"\]/);
  assert.match(types, /automorphyFactor\(\): never/);
  for (const name of ["reduce_max_steps", "theta_q_max"]) {
    assert.doesNotMatch(abi, new RegExp(`fn rm_elliptic_wasm_${name}\\b`));
    assert.ok(!abi.includes(`c"${name}"`), `numbered ABI exposes ${name}`);
    const member = name.replace(/_([a-z])/g, (_match, letter: string) => letter.toUpperCase());
    assert.ok(!types.includes(`${member}(`), `wrapper exposes ${name}`);
  }
});
