import { PsychroError } from "../../wasm/js/psychro.js";
import type { Psychro } from "../../wasm/js/psychro.js";
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Psychro | undefined;
let errorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { code });
export function setEngine(value: Psychro): void {
  current = value;
}
export function engine(): Psychro {
  if (!current) throw new Error("Excel engine has not been set");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof PsychroError)) throw error;
    const numeric = [
      "out_of_range",
      "non_finite",
      "inconsistent_inputs",
      "no_convergence",
      "invalid_input",
      "no_value",
    ].includes(error.kind);
    throw errorFactory(numeric ? "#NUM!" : "#VALUE!", error.message);
  }
}

export function excelError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
