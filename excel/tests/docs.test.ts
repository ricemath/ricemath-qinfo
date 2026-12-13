import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(document: string, language: string): string {
  const tail = document.split(marker)[1];
  assert.ok(tail, "missing example output marker");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(tail);
  assert.ok(match, `missing ${language} block after example marker`);
  return `${match[1] ?? ""}\n`;
}
function compareLines(actual: string, expected: string): void {
  const found = actual.split("\n");
  const wanted = expected.split("\n");
  for (let i = 0; i < Math.max(found.length, wanted.length); i++)
    assert.equal(found[i], wanted[i], `example output line ${String(i + 1)}`);
}
await test("Given the document, when the example runs, then every output line agrees", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const path = process.env.RICEMATH_QINFO_WASM;
  assert.ok(path, "RICEMATH_QINFO_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", exampleUrl.pathname, path],
    {
      encoding: "utf8",
      timeout: 10_000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  compareLines(result.stdout, block(document, "text"));
});
await test("Given a changed output line, when compared, then its line number is reported", async (): Promise<void> => {
  const output = block(await readFile(documentUrl, "utf8"), "text");
  const lines = output.split("\n");
  lines[2] = `${lines[2] ?? ""} changed`;
  assert.throws((): void => {
    compareLines(output, lines.join("\n"));
  }, /example output line 3/);
});
await test("Given the example source, when documented, then its TypeScript block is exact", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  assert.equal(block(document, "ts"), await readFile(exampleUrl, "utf8"));
});
await test("Given metadata, when reading the document, then every function and required section exists", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(document.includes(`QINFO.${id}`), id);
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${section}\n`), section);
  for (const section of ["How it works", "Build and sideload", "Lint and tests", "Example"])
    assert.ok(document.includes(`### ${section}\n`), section);
  assert.match(document, /owner steps/i);
  assert.ok(!document.includes("TODO"));
});
