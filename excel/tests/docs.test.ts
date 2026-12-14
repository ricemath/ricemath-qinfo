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
  assert.ok(document.includes("Upload My Add-in"), "sideload instructions");
  assert.ok(!document.includes("TODO"));
});

await test("Given each function section, when its Excel example is replayed, then the displayed result agrees", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const { load } = await import("../../wasm/js/qinfo.js");
  const { setEngine } = await import("../src/engine.ts");
  const functions = await import("../src/functions.ts");
  const path = process.env.RICEMATH_QINFO_WASM;
  assert.ok(path);
  setEngine(await load(await readFile(path)));
  const bound = functions as unknown as Record<
    string,
    (...args: (number | number[][])[]) => number | number[][]
  >;
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    const name = id.toLowerCase();
    const section = document.split(`### ${name}\n`)[1]?.split("\n### ")[0];
    assert.ok(section, `missing section ${id}`);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ])
      assert.ok(section.includes(`**${label}:**`), `${id}: ${label}`);
    const example = /```excel\n=QINFO\.([A-Z_]+)\(([^\n]*)\)\n```\n\n```text\n([^\n]+)\n```/.exec(
      section,
    );
    assert.ok(example, `missing executable example ${id}`);
    assert.equal(example[1], id);
    const args = example[2] ?? "";
    const tokens = args.match(/\{[^{}]*\}|[^,]+/g) ?? [];
    const values = tokens.map((token: string): number | number[][] => {
      if (token.startsWith("{"))
        return token
          .slice(1, -1)
          .split(";")
          .map((row: string): number[] => row.split(",").map(Number));
      return Number(token);
    });
    const fn = bound[name];
    assert.ok(fn, id);
    const result = fn(...values);
    const rows = typeof result === "number" ? [[result]] : result;
    const actual = rows
      .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
      .join("; ");
    assert.equal(actual, example[3], id);
  }
});

await test("Given the Excel pages, when read, then navigation, exact plain words and user sections remain complete", async (): Promise<void> => {
  const reference = await readFile(
    new URL("../../docs/pages/functions.md", import.meta.url),
    "utf8",
  );
  const document = await readFile(documentUrl, "utf8");
  const native = await readFile(new URL("../../docs/excel-xll.md", import.meta.url), "utf8");
  const languages = reference
    .split("\n")
    .find((line: string): boolean => line.startsWith("**Languages:**"));
  assert.ok(languages);
  const footer = reference.slice(reference.lastIndexOf("\n---\n")).trim();
  for (const page of [document, native]) {
    assert.ok(page.includes(languages));
    assert.ok(page.trimEnd().endsWith(footer));
    let previous = 0;
    for (const title of [
      "Install",
      "Quick start",
      "Functions",
      "Errors",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
    ]) {
      const position = page.indexOf(`\n## ${title}\n`);
      assert.ok(position > previous, `${title} must follow the previous section`);
      previous = position;
    }
    for (const match of page.matchAll(/\]\(([^)]+)\)/g))
      assert.match(match[1] ?? "", /^(?:https:\/\/|#)/, "absolute or local anchor link");
  }
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    const name = id.toLowerCase();
    const section = document.split(`### ${name}\n`)[1]?.split("\n### ")[0];
    const source = reference.split(`### ${name}\n`)[1]?.split("\n### ")[0];
    assert.ok(section);
    assert.ok(source);
    const plain = (text: string): string | undefined =>
      /\*\*In plain words:\*\* (.*)/.exec(text)?.[1];
    assert.equal(plain(section), plain(source), id);
    assert.ok(section.includes("| Name | Type | Unit | Meaning | Limits |"), id);
    assert.ok(document.includes(`[QINFO.${id}](#${name})`), id);
    assert.ok(native.includes(`docs/excel.md#${name})`), id);
  }
});
