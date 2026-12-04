import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const home = process.env.HOME ?? "";
const tools = process.env.RICEMATH_JS_TOOLS ?? path.join(home, ".local/share/ricemath-js-tools");
const require = createRequire(path.join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = path.dirname(fileURLToPath(import.meta.url));

const config = ts.readConfigFile(path.join(here, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, here);
const program = ts.createProgram({
  rootNames: [...parsed.fileNames, ...ts.sys.readDirectory(path.join(here, "tests"), [".ts"])],
  options: {
    ...parsed.options,
    types: ["node"],
    typeRoots: [path.join(tools, "node_modules/@types")],
  },
});

export default tseslint.config(
  { ignores: ["**/*.mjs"] },
  {
    basePath: here,
    extends: [tseslint.configs.strictTypeChecked, tseslint.configs.stylisticTypeChecked],
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: here,
      },
    },
    rules: {
      "no-warning-comments": [
        "error",
        { terms: ["todo", "fixme", "xxx", "hack"], location: "anywhere" },
      ],
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
