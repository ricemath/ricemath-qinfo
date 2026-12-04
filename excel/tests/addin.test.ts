import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function run(command: string[], cwd = root): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...command], {
    cwd,
    encoding: "utf8",
  });
}
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "qinfo-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  return dir;
}
function change(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}
await test("Given generated metadata, when checked, then all 54 functions have typed parameters", (): void => {
  assert.equal(run(["functions-json", "--check"]).status, 0);
  const data = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string; parameters: { name: string; dimensionality: string }[] }[];
  };
  assert.equal(data.functions.length, 54);
  const bloch = data.functions.find((fn) => fn.id === "BLOCH_VECTOR");
  assert.deepEqual(
    bloch?.parameters.map((p) => [p.name, p.dimensionality]),
    [["rho", "matrix"]],
  );
  const kron = data.functions.find((fn) => fn.id === "KRON");
  assert.deepEqual(
    kron?.parameters.map((p) => p.dimensionality),
    ["scalar", "matrix", "scalar", "matrix"],
  );
});
await test("Given changed param text, when checked, then the first difference names its function", (): void => {
  const dir = sandbox();
  change(dir, "src/functions.ts", "@param rho Dimensionless", "@param rho Changed dimensionless");
  const result = run(["functions-json", "--check"], dir);
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /line \d+.*BLOCH_VECTOR/);
});
await test("Given missing documentation, when generated, then the function is named", (): void => {
  for (const [from, to] of [
    ["Return the three Bloch coordinates of a qubit matrix.", ""],
    [
      "@param rho Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries.",
      "@param rho",
    ],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    change(dir, "src/functions.ts", from, to);
    const result = run(["functions-json"], dir);
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /BLOCH_VECTOR/);
  }
});
await test("Given valid or damaged manifests, when checked, then namespace, resources and XML are validated", (): void => {
  assert.equal(run(["check-manifest"]).status, 0);
  for (const [from, to] of [
    [">QINFO<", ">WRONG<"],
    ["/excel/src/functions.html", "/missing.html"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    change(dir, "manifest.xml", from, to);
    assert.notEqual(run(["check-manifest"], dir).status, 0);
  }
});
await test("Given metadata and registration, when compared, then every id occurs exactly once", (): void => {
  const source = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const data = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const ids = [...source.matchAll(/^\s+([A-Z][A-Z_]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), data.functions.map((fn) => fn.id).sort());
});
