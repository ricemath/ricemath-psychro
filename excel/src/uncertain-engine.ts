import type { FunctionName, Variant } from "../../wasm/js/psychro.js";
import { engine, excelError } from "./engine.ts";
export type UncertainRows = (number | string | Error)[][];

// Read the wasm uncertainty ABI directly so notes stay in cells rather than console output.
export function uncertain(
  name: FunctionName,
  variant: Variant,
  values: number[],
  spreads: (number | null | undefined)[],
  f32: boolean,
): UncertainRows {
  const psy = engine();
  const info = psy.functions[name];
  const exports = psy.exports;
  const memory = exports.memory as WebAssembly.Memory;
  const invoke = (key: string, ...args: number[]): number =>
    (exports[key] as (...args: number[]) => number)(...args);
  const readText = (ptr: number, len: number): string =>
    new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len));
  const args = new Float64Array(memory.buffer, invoke("psy_args_ptr"), 8);
  const std = new Float64Array(memory.buffer, invoke("psy_std_ptr"), 8);
  values.forEach((v, i) => {
    const sd = spreads[i] ?? 0;
    if (!Number.isFinite(sd) || sd < 0)
      throw excelError("#NUM!", `std_dev of input ${info.inputs[i] ?? ""} is invalid`);
    args[i] = f32 ? Math.fround(v) : v;
    std[i] = f32 ? Math.fround(sd) : sd;
  });
  const status = invoke("psy_call_u", info.index, variant === "ip" ? 1 : 0);
  if (status !== 0) {
    const kind = readText(invoke("psy_error_kind"), invoke("psy_error_kind_len"));
    const input = readText(invoke("psy_error_input"), invoke("psy_error_input_len"));
    throw excelError("#NUM!", `${kind}: ${input}`);
  }
  const output = new Float64Array(memory.buffer, invoke("psy_u_value_ptr"), 8);
  const sd = new Float64Array(memory.buffer, invoke("psy_u_std_ptr"), 8);
  const notes = new Int32Array(memory.buffer, invoke("psy_u_note_ptr"), 8);
  return info.outputs.map((_, k) => {
    const text = readText(invoke("psy_u_text", k), invoke("psy_u_text_len", k));
    if (notes[k] === 2)
      return [excelError("#N/A", text), excelError("#N/A", text), text];
    const value = output[k] ?? NaN;
    const uncertainty = sd[k] ?? NaN;
    return [
      f32 ? Math.fround(value) : value,
      f32 ? Math.fround(uncertainty) : uncertainty,
      notes[k] === 1 ? `near_limit: ${text || "formula seam"}` : "",
    ];
  });
}
