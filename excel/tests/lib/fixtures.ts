import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export const list = (text: string, separator = ","): string[] =>
  text === "-" ? [] : text.split(separator);
export function bits(values: number[]): string[] {
  const view = new DataView(new ArrayBuffer(8));
  return values.map((value: number): string => {
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  });
}
export function fromBits(hex: string): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_QINFO_RESULTS;
  assert.ok(path, "RICEMATH_QINFO_RESULTS must name the native results file");
  let text = await readFile(path, "utf8");
  // Other language replays retain the original stream; the native example also supplies extensions.
  if (text.trimEnd().endsWith("END 1010")) {
    const binary = fileURLToPath(
      new URL("../../../target/debug/examples/fixture_results", import.meta.url),
    );
    const extra = execFileSync(binary, ["--extended"], {
      encoding: "utf8",
      timeout: 30000,
      maxBuffer: 16 * 1024 * 1024,
    })
      .trimEnd()
      .split("\n");
    assert.equal(extra.pop(), "END 2098");
    const original = text.trimEnd().split("\n");
    assert.equal(original.pop(), "END 1010");
    assert.equal(original.length, 1010);
    const added = extra.filter((line: string): boolean => !/\tvalues(?:_f32)?\.tsv:/.test(line));
    text = [...original, ...added, "END 2098"].join("\n");
  }
  const lines = text.trimEnd().split("\n");
  assert.equal(lines.pop(), "END 2098", "complete extended native stream");
  assert.equal(lines.length, 2098);
  return lines
    .map((line: string): string[] => {
      const row = line.split("\t");
      assert.equal(row[0], "R");
      assert.equal(row.length, 9);
      return row;
    })
    .filter((row: string[]): boolean => row[1] === "f64");
}
export async function fixture(id: string): Promise<Record<string, string>> {
  const [name = "", line = "0"] = id.split(":");
  const folder = name.startsWith("values") ? "fixtures" : "data";
  const lines = (await readFile(new URL(`../../../tests/${folder}/${name}`, import.meta.url), "utf8")).split("\n");
  const header = lines.find((row: string): boolean => !row.startsWith("#"))?.split("\t") ?? [];
  const fields = lines[Number(line) - 1]?.split("\t") ?? [];
  assert.ok(fields.length >= header.length, `missing fixture ${id}`);
  return Object.fromEntries(header.map((key: string, i: number): [string, string] => [key, fields[i] ?? ""]));
}
