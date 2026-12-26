import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const metadataPath = "excel/generated/functions.json";
const page = "excel/src/functions.html";
const script = "excel/src/register.js";
const resources = new Map([
  [page, page],
  [script, "excel/src/register.ts"],
  [metadataPath, metadataPath],
]);
function shape(type) {
  if (!/^(number|string|boolean|unknown)(\[\]\[\])?$/.test(type)) fail(`Unsupported type ${type}`);
  return {
    type: type.replace(/\[\]/g, "").replace("unknown", "any"),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\s{]+)\s*\{/g,
    )) {
      const lines = match[1].split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const start = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, start).join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      if (lines.some((line) => line.startsWith("@param") && !/^@param\s+\w+\s+\S/.test(line)))
        fail(`${id}: missing @param text`);
      const parameters = match[3].trim()
        ? match[3]
            .split(",")
            .filter((p) => p.trim())
            .map((param) => {
              const [name, type] = param.trim().split(/:\s*/);
              const doc = lines
                .find((line) => line.startsWith(`@param ${name} `))
                ?.slice(name.length + 8)
                .trim();
              if (!doc) fail(`${id}: missing @param ${name} text`);
              return { name, description: doc, ...shape(type) };
            })
        : [];
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (functions.length === 0) fail("No custom functions found");
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}
function functionsJson(check) {
  const expected = metadata();
  if (!check) {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, metadataPath), expected);
    return;
  }
  const actual = read(metadataPath).split("\n");
  let id = "metadata";
  const lines = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    id = /"id": "([^"]+)"/.exec(lines[i] ?? "")?.[1] ?? id;
    if (lines[i] !== actual[i]) fail(`${id}: ${metadataPath} differs at line ${i + 1}`);
  }
}
function checkManifest() {
  const xml = read("excel/manifest.xml")
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/<\?[\s\S]*?\?>/g, "");
  const stack = [];
  let roots = 0;
  const tokens = xml.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("Malformed XML tokens");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*(\/?)>$/.exec(
      token,
    );
    if (!tag) fail("Malformed XML tag");
    const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
    if (new Set(attrs).size !== attrs.length) fail("Duplicate XML attribute");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Malformed XML nesting");
    } else {
      if (!stack.length && ++roots > 1) fail("Multiple XML roots");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Invalid manifest GUID");
  if (!/<bt:String id="Namespace" DefaultValue="ELLIPTIC"\s*\/>/.test(xml))
    fail("Invalid namespace: expected ELLIPTIC");
  if (!xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Invalid manifest Version");
  for (const [, id] of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!xml.includes(` id="${id}"`)) fail(`Missing manifest resource id: ${id}`);
  for (const match of xml.matchAll(/(?:<bt:Url|<SourceLocation)\s[^>]*DefaultValue="([^"]+)"/g)) {
    const url = new URL(match[1]);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      !resources.has(path) ||
      !existsSync(join(root, resources.get(path)))
    )
      fail(`Missing manifest resource: ${match[1]}`);
  }
}
function build(out) {
  checkManifest();
  const wasm = join(root, "target/wasm/elliptic-modular.wasm");
  if (!existsSync(wasm)) fail(`Required wasm module is missing: ${wasm}`);
  functionsJson(true);
  execFileSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--noEmit", "false", "--rootDir", root, "--outDir", out],
    { cwd: root, stdio: "inherit" },
  );
  const copy = (from, to) => {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    cpSync(join(root, from), join(out, to));
  };
  const copies = [page, metadataPath, "excel/manifest.xml", "excel/package.json"];
  for (const path of [...copies, "wasm/js/elliptic-modular.js"]) copy(path, path);
  copy("target/wasm/elliptic-modular.wasm", "excel/src/ricemath_elliptic_modular_wasm.wasm");
  for (const path of resources.keys())
    if (!existsSync(join(out, path))) fail(`Missing build resource: ${path}`);
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(resolve(argument));
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
