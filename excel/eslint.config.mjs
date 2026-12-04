import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
const require = createRequire(resolve(process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
if (!typescript.versionMajorMinor) throw new Error("TypeScript is required");
const root = fileURLToPath(new URL(".", import.meta.url));
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      project: "./tsconfig.json",
      tsconfigRootDir: root,
      programs: [typescript.createProgram(["excel/src/engine.ts", "excel/src/functions.ts", "excel/tests/dispatch.test.ts"].map((path) => resolve(root, "..", path)), {
        ...typescript.readConfigFile(resolve(root, "tsconfig.json"), typescript.sys.readFile).config.compilerOptions,
        ...typescript.parseJsonConfigFileContent(typescript.readConfigFile(resolve(root, "tsconfig.json"), typescript.sys.readFile).config, typescript.sys, root).options,
        types: ["node"],
        typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
      })],
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
