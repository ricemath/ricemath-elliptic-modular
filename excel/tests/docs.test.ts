import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.notEqual(start, -1, "Missing example output marker");
  const fence = `\n\`\`\`${language}\n`;
  const opening = document.indexOf(fence, start);
  assert.notEqual(opening, -1, `Missing ${language} block after example marker`);
  const content = opening + fence.length;
  const end = document.indexOf("\n```", content);
  assert.notEqual(end, -1, `Unclosed ${language} block`);
  return {
    text: document.slice(content, end) + "\n",
    line: document.slice(0, content).split("\n").length,
  };
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text");
  const lines = expected.text.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(actual[i], lines[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the head, when the Excel example runs, then documented output and source match", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const wasm = process.env.RICEMATH_ELLIPTIC_MODULAR_WASM;
  assert.ok(wasm, "RICEMATH_ELLIPTIC_MODULAR_WASM is not set");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(
    block(document, "ts").text,
    readFileSync(new URL("excel/examples/example.ts", root), "utf8"),
  );
});

await test("Given a changed output line, when compared, then failure names the document line", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const expected = block(document, "text");
  const lines = expected.text.trimEnd().split("\n");
  for (let i = 0; i < lines.length; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    const modified = document.replace(expected.text, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(modified, expected.text);
      },
      { message: new RegExp(`docs/excel\\.md line ${String(expected.line + i)}\\b`) },
    );
  }
  assert.throws((): void => {
    compareOutput(document, "");
  }, /docs\/excel\.md line/);
  assert.throws((): void => {
    compareOutput(document, expected.text + "extra\n");
  }, /docs\/excel\.md line/);
});

await test("Given the document, when checked, then all IDs, required sections and owner steps exist", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`ELLIPTIC.${id}\``), `Missing Excel name ${id}`);
  }
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), `Missing section ${section}`);
  }
  assert.match(document, /Owner steps/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /\bTODO\b/);
  const readme = readFileSync(new URL("README.md", root), "utf8");
  assert.equal(
    readme
      .split("\n")
      .filter(
        (line: string): boolean =>
          line.startsWith("**Languages:** ") &&
          line.includes(
            "[Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md)",
          ),
      ).length,
    1,
  );
});
