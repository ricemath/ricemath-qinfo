import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { evaluate, loadEngine } from "./lib/formula.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const metadataUrl = new URL("../generated/functions.json", import.meta.url);
const path = process.env.RICEMATH_QINFO_WASM;
assert.ok(path, "RICEMATH_QINFO_WASM must name the wasm module");
await loadEngine(path);

const blocks = (document: string): string[][] =>
  [...document.matchAll(/```excel\n([\s\S]*?)\n```/g)].map((m: RegExpMatchArray): string[] =>
    (m[1] ?? "").split("\n"),
  );

await test("Given each excel block of the page, when its formula runs, then the shown result agrees", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const found = blocks(document);
  assert.ok(found.length >= 54, "one example for each function and the quick start");
  for (const [formula, ...shown] of found) {
    assert.ok(formula, "empty block");
    assert.equal(shown.join("\n"), evaluate(formula), formula);
  }
});
await test("Given the metadata, when the page is read, then each function has a section and an example", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(await readFile(metadataUrl, "utf8")) as {
    functions: { id: string }[];
  };
  const shown = blocks(document).map((b: string[]): string => b[0] ?? "");
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`### \`${id}\`\n`), `section ${id}`);
    assert.ok(
      shown.some((f: string): boolean => f.startsWith(`=QINFO.${id}(`)),
      `example ${id}`,
    );
  }
});
await test("Given a changed result, when compared, then the check fails", (): void => {
  assert.notEqual(evaluate("=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})") + "1", "0.500000000000");
});
