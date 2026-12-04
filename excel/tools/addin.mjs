import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const files = ["excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"];
const metadataPath = "excel/generated/functions.json";
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .sort()
    .filter((p) => p.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export const (\w+) = bind\("\w+", "([a-z]+)"\);/g,
    )) {
      const [, comment, symbol, kinds] = match;
      const text = comment.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(text)?.[1];
      if (!id) continue;
      const description = text.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      if (symbol.toUpperCase() !== id || functions.some((f) => f.id === id))
        fail(`${id}: invalid id`);
      const tags = [...text.matchAll(/@param\s+([^@]+)/g)].flatMap((m) => {
        const value = m[1].trim();
        if (!value.startsWith("args ")) return [value];
        return value
          .slice(5)
          .replace(/^Dimensionless inputs; /, "")
          .split(/(?:\.;|;)\s+(?=[a-z_]+(?:, [a-z_]+)* (?:[A-Z]|n nonempty))/)
          .flatMap((part) => {
            const group = /^([a-z_]+(?:, [a-z_]+)*)\s+([\s\S]+)$/.exec(part);
            return group ? group[1].split(", ").map((name) => `${name} ${group[2]}`) : [part];
          });
      });
      if (tags.length !== kinds.length) fail(`${id}: parameter count differs from binding`);
      const parameters = tags.map((tag, i) => {
        const parts = /^(\w+)\s+(\S[\s\S]*)$/.exec(tag.trim());
        if (!parts) fail(`${id}: parameter lacks text`);
        return {
          name: parts[1],
          description: parts[2],
          type: "number",
          dimensionality: /[vtelpb]/.test(kinds[i]) ? "matrix" : "scalar",
        };
      });
      const resultText = /@returns\s+([^@]+)/.exec(text)?.[1].trim();
      if (!resultText) fail(`${id}: missing result`);
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: {
          type: "number",
          dimensionality: /column|row:/.test(resultText) ? "matrix" : "scalar",
        },
      });
    }
    if (
      (source.match(/@customfunction\b/g) ?? []).length !==
      functions.filter((f) => source.includes(`@customfunction ${f.id}\n`)).length
    )
      fail(`${file}: unsupported custom function declaration`);
  }
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}
function functionsJson(check) {
  const expected = metadata();
  if (!check) {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, metadataPath), expected);
    return;
  }
  const actual = existsSync(resolve(root, metadataPath)) ? read(metadataPath) : "";
  const lines = expected.split("\n"),
    old = actual.split("\n");
  let id = "metadata";
  for (let i = 0; i < Math.max(lines.length, old.length); i++) {
    id = /"id": "([^"]+)"/.exec(lines[i] ?? "")?.[1] ?? id;
    if (lines[i] !== old[i])
      fail(`functions.json line ${i + 1} (${id}) differs: expected ${lines[i] ?? "EOF"}`);
  }
}
// The manifest uses a small XML subset; reject declarations other than the XML header.
function xmlCheck(xml) {
  const stack = [];
  let roots = 0;
  const clean = xml.replace(/^<\?xml[^?]*\?>/, "").replace(/<!--[\s\S]*?-->/g, "");
  for (const token of clean.match(/<[^>]*>|[^<]+|</g) ?? []) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)
      )
        fail("Invalid XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<]*")*)\s*(\/?)>$/.exec(token);
    if (!tag) fail(`Invalid XML: ${token}`);
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML element");
    } else {
      if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
      const names = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(names).size !== names.length) fail("Duplicate XML attribute");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Incomplete XML");
}
function checkManifest() {
  const xml = read("excel/manifest.xml");
  xmlCheck(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid manifest Id");
  if (
    !/<bt:String id="Functions.Namespace" DefaultValue="QINFO"\s*\/>/.test(xml) ||
    !/<Namespace resid="Functions.Namespace"\s*\/>/.test(xml)
  )
    fail("Invalid namespace: expected QINFO");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`))
    fail("Manifest Version differs from package.json");
  const resources = [
    ...xml.matchAll(
      /(?:DefaultValue|SourceLocation)="(https:[^"]+)"|<SourceLocation DefaultValue="(https:[^"]+)"/g,
    ),
  ];
  if (!resources.length) fail("Missing manifest resources");
  for (const match of resources) {
    const url = new URL(match[1] ?? match[2]);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !files.includes(path) ||
      !existsSync(resolve(root, path))
    )
      fail(`Missing build resource: ${url.href}`);
  }
  const ids = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const m of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!ids.has(m[1])) fail(`Missing resource id: ${m[1]}`);
}
function build(out) {
  checkManifest();
  functionsJson(true);
  if (!out) fail("build requires an output directory");
  const dest = resolve(out);
  const compiled = spawnSync(
    "tsc",
    [
      "-p",
      resolve(root, "excel/tsconfig.json"),
      "--rootDir",
      root,
      "--outDir",
      dest,
      "--noEmitOnError",
    ],
    { stdio: "inherit" },
  );
  if (compiled.error || compiled.status !== 0) fail("TypeScript build failed");
  for (const path of [...files, "wasm/js/qinfo.js"]) {
    const target = resolve(dest, path);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(resolve(root, path), target);
  }
  copyFileSync(resolve(root, "excel/manifest.xml"), resolve(dest, "manifest.xml"));
  const wasm = resolve(root, "target/wasm/ricemath_qinfo_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(dest, "excel/src/ricemath_qinfo_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
