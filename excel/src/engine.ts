import { KIND, QinfoError } from "../../wasm/js/qinfo.js";
import type { Qinfo } from "../../wasm/js/qinfo.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Qinfo | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Qinfo): void {
  current = value;
}
export function engine(): Qinfo {
  if (!current) throw new Error("QINFO engine is not initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof QinfoError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.field}: ${error.reason}`);
  }
}

export function integer(value: number, name: string, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max)
    throw new QinfoError(
      KIND.INVALID_INPUT,
      "invalid_input",
      name,
      `must be an integer in ${String(min)}..${String(max)}`,
    );
  return value;
}
export function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (value: number): number[] => [value]);
}
