import { readFile } from "node:fs/promises";
import { load } from "../../../wasm/js/qinfo.js";
import { setEngine } from "../../src/engine.ts";
import * as functions from "../../src/functions.ts";

type Range = number[][];
type Cell = (...args: (number | Range)[]) => number | Range;
const table = functions as unknown as Record<string, Cell | undefined>;

/** Load the wasm module that the worksheet functions call. */
export async function loadEngine(path: string): Promise<void> {
  setEngine(await load(await readFile(path)));
}

/** Split text at the commas that are outside braces. */
function split(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p: string): string => p.trim());
}

function argument(text: string): number | Range {
  if (!text.startsWith("{")) return Number(text);
  return [text.slice(1, -1).split(",").map(Number)];
}

/** Evaluate `=QINFO.NAME(args)` as Excel would show it: 12 significant digits, or the cell error. */
export function evaluate(formula: string): string {
  const m = /^=QINFO\.([A-Z0-9_]+)\((.*)\)$/.exec(formula);
  const name = m?.[1];
  const fn = name === undefined ? undefined : table[name.toLowerCase()];
  if (fn === undefined || m?.[2] === undefined) throw new Error(`bad formula ${formula}`);
  try {
    const value = fn(...split(m[2]).map(argument));
    const rows = typeof value === "number" ? [[value]] : value;
    return rows
      .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}
