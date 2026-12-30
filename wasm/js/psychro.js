/* ES module over the ricemath-psychro WebAssembly exports.
 * Pass the module bytes to load, or call load() with no argument to load the
 * psychro.wasm file packaged next to this file (npm package @ricemath/psychro).
 * The calculator pages keep tools/docsgen/assets/psychro.js.
 */
"use strict";

import { withForms } from "./forms.js";

const textDecoder = new TextDecoder();

/**
 * The exports of psychro.wasm that this wrapper calls. A named f32 export
 * `<name>_f32` is read through the string index.
 * @typedef {{
 *   memory: WebAssembly.Memory,
 *   psy_function_count: () => number,
 *   psy_function_name: (i: number) => number,
 *   psy_function_name_len: (i: number) => number,
 *   psy_input_count: (i: number) => number,
 *   psy_input_name: (i: number, k: number) => number,
 *   psy_input_name_len: (i: number, k: number) => number,
 *   psy_output_count: (i: number) => number,
 *   psy_output_name: (i: number, k: number) => number,
 *   psy_output_name_len: (i: number, k: number) => number,
 *   psy_has_variant: (i: number, variant: number) => number,
 *   psy_error_kind: () => number,
 *   psy_error_kind_len: () => number,
 *   psy_error_input: () => number,
 *   psy_error_input_len: () => number,
 *   psy_args_ptr: () => number,
 *   psy_args_ptr_f32: () => number,
 *   psy_out_ptr: () => number,
 *   psy_out_ptr_f32: () => number,
 *   psy_call: (index: number, variant: number) => number,
 * } & Record<string, unknown>} PsyExports
 */

/**
 * One function of the module, as `describe` reads it.
 * @typedef {{
 *   index: number,
 *   name: string,
 *   inputs: readonly string[],
 *   outputs: readonly string[],
 *   variants: readonly string[],
 * }} FunctionInfo
 */

/**
 * Result codes of `psy_call` and the named f32 exports.
 * The values are `Code` in `wasm/src/lib.rs`.
 */
export const CODE = Object.freeze({
  OK: 0,
  OUT_OF_RANGE: 1,
  INCONSISTENT_INPUTS: 2,
  NO_CONVERGENCE: 3,
  NON_FINITE: 4,
  UNKNOWN_FUNCTION: 100,
  UNKNOWN_VARIANT: 101,
});

/**
 * Failure of a psychrometric call. `code` 0 is never thrown.
 * `kind` is the text of `psy_error_kind` for codes 1 to 4,
 * `unknown_function` for 100, and `unknown_variant` for 101.
 */
export class PsychroError extends Error {
  /** @override */
  name = "PsychroError";

  /**
   * @param {number} code
   * @param {string} kind
   * @param {string} input
   * @param {string} fn
   * @param {string} variant
   * @param {string} [text]
   */
  constructor(code, kind, input, fn, variant, text) {
    const label = variant === "" ? fn : `${fn} (${variant})`;
    const message = text !== undefined
      ? `${label}: ${text}`
      : input !== ""
      ? `${label}: ${kind} on input ${input}`
      : `${label}: ${kind}`;
    super(message);
    this.code = code;
    this.kind = kind;
    this.input = input;
    this.fn = fn;
    this.variant = variant;
  }
}

/**
 * @param {ArrayBuffer} buffer
 * @param {number} ptr
 * @param {number} len
 * @returns {string}
 */
function utf8(buffer, ptr, len) {
  return textDecoder.decode(new Uint8Array(buffer, ptr, len));
}

/**
 * @param {PsyExports} exports
 * @returns {{ names: readonly string[], functions: Readonly<Record<string, FunctionInfo>> }}
 */
function describe(exports) {
  const count = exports.psy_function_count();
  /** @type {string[]} */
  const names = [];
  /** @type {Record<string, FunctionInfo>} */
  const functions = {};
  for (let i = 0; i < count; i++) {
    const name = utf8(exports.memory.buffer, exports.psy_function_name(i), exports.psy_function_name_len(i));
    /** @type {string[]} */
    const inputs = [];
    const inputCount = exports.psy_input_count(i);
    for (let k = 0; k < inputCount; k++) {
      inputs.push(utf8(exports.memory.buffer, exports.psy_input_name(i, k), exports.psy_input_name_len(i, k)));
    }
    /** @type {string[]} */
    const outputs = [];
    const outputCount = exports.psy_output_count(i);
    for (let k = 0; k < outputCount; k++) {
      outputs.push(utf8(exports.memory.buffer, exports.psy_output_name(i, k), exports.psy_output_name_len(i, k)));
    }
    /** @type {string[]} */
    const variants = [];
    if (exports.psy_has_variant(i, 0) !== 0) variants.push("si");
    if (exports.psy_has_variant(i, 1) !== 0) variants.push("ip");
    names.push(name);
    functions[name] = Object.freeze({
      index: i,
      name: name,
      inputs: Object.freeze(inputs),
      outputs: Object.freeze(outputs),
      variants: Object.freeze(variants),
    });
  }
  return { names: Object.freeze(names), functions: Object.freeze(functions) };
}

/**
 * A measured input `{ value, stdDev }`. Anything else that is not a number is a TypeError.
 * An `Uncertain` object of the RiceMath uncertain library is refused, because its correlations
 * would be lost.
 * @param {string} input
 * @param {unknown} item
 * @returns {{ value: number, stdDev: number }}
 */
function measuredOf(input, item) {
  if (item === null || typeof item !== "object") throw new TypeError("input " + input + " is not a number");
  const ctor = /** @type {{ constructor?: { name?: string } }} */ (item).constructor;
  if (ctor !== undefined && ctor !== Object && ctor.name === "Uncertain") {
    throw new TypeError(
      "input " + input + " is an Uncertain object: its correlations would be lost; pass { value, stdDev } records",
    );
  }
  const rec = /** @type {Record<string, unknown>} */ (item);
  if (typeof rec.value !== "number") throw new TypeError("input " + input + ": value is not a number");
  if (typeof rec.stdDev !== "number") throw new TypeError("input " + input + ": stdDev is not a number");
  return { value: rec.value, stdDev: rec.stdDev };
}

// Throws TypeError before any export: unknown name, a variant other than "si" or "ip",
// a missing input, an extra input name, or a value that is not a number.
/**
 * @param {Readonly<Record<string, FunctionInfo>>} functions
 * @param {string} name
 * @param {string} variant
 * @param {unknown} inputs
 * @returns {{ info: FunctionInfo, variantCode: number, values: number[], spreads: number[] | null }}
 */
function resolve(functions, name, variant, inputs) {
  const info = functions[name];
  if (info === undefined) throw new TypeError("unknown function " + name);
  if (variant !== "si" && variant !== "ip") throw new TypeError('variant must be "si" or "ip"');
  if (inputs === null || typeof inputs !== "object") throw new TypeError("inputs must be an object");
  const record = /** @type {Record<string, unknown>} */ (inputs);
  for (let k = 0; k < info.inputs.length; k++) {
    if (!Object.hasOwn(record, info.inputs[k])) throw new TypeError("missing input " + info.inputs[k]);
  }
  const keys = Object.keys(record);
  for (let k = 0; k < keys.length; k++) {
    if (info.inputs.indexOf(keys[k]) < 0) throw new TypeError("unknown input " + keys[k]);
  }
  /** @type {number[]} */
  const values = [];
  /** @type {number[] | null} */
  let spreads = null;
  for (let k = 0; k < info.inputs.length; k++) {
    const value = record[info.inputs[k]];
    if (typeof value !== "number") {
      // Only now, after the plain check failed, look for a measured record.
      const measured = measuredOf(info.inputs[k], value);
      if (spreads === null) spreads = values.map(() => 0);
      values.push(measured.value);
      spreads.push(measured.stdDev);
      continue;
    }
    values.push(value);
    if (spreads !== null) spreads.push(0);
  }
  return { info: info, variantCode: variant === "ip" ? 1 : 0, values: values, spreads: spreads };
}

/**
 * @param {PsyExports} exports
 * @param {number} code
 * @param {string} name
 * @param {string} variant
 * @returns {never}
 */
function fail(exports, code, name, variant) {
  /** @type {string} */
  let kind;
  /** @type {string} */
  let input;
  if (code === CODE.UNKNOWN_FUNCTION) {
    kind = "unknown_function";
    input = "";
  } else if (code === CODE.UNKNOWN_VARIANT) {
    kind = "unknown_variant";
    input = "";
  } else {
    kind = utf8(exports.memory.buffer, exports.psy_error_kind(), exports.psy_error_kind_len());
    input = utf8(exports.memory.buffer, exports.psy_error_input(), exports.psy_error_input_len());
  }
  throw new PsychroError(code, kind, input, name, variant);
}

// A new typed-array view each call: the instance can grow `memory`.
// A Float32Array store rounds each input the way `Math.fround` does.
/**
 * @param {PsyExports} exports
 * @param {Readonly<Record<string, FunctionInfo>>} functions
 * @param {string} name
 * @param {string} variant
 * @param {unknown} inputs
 * @param {boolean} f32
 * @returns {Readonly<Record<string, number>>}
 */
function invoke(exports, functions, name, variant, inputs, f32) {
  const ready = resolve(functions, name, variant, inputs);
  if (ready.spreads !== null) {
    if (f32) throw new TypeError("numbers with a standard deviation need the f64 call");
    return invokeU(exports, name, variant, ready);
  }
  /** @type {Float32ArrayConstructor | Float64ArrayConstructor} */
  const FloatArray = f32 ? Float32Array : Float64Array;
  const argsPtr = f32 ? exports.psy_args_ptr_f32() : exports.psy_args_ptr();
  const args = new FloatArray(exports.memory.buffer, argsPtr, 8);
  for (let k = 0; k < ready.values.length; k++) args[k] = ready.values[k];
  const code = f32
    ? /** @type {(variant: number) => number} */ (exports[name + "_f32"])(ready.variantCode)
    : exports.psy_call(ready.info.index, ready.variantCode);
  if (code !== CODE.OK) fail(exports, code, name, variant);
  const outPtr = f32 ? exports.psy_out_ptr_f32() : exports.psy_out_ptr();
  const out = new FloatArray(exports.memory.buffer, outPtr, 8);
  /** @type {Record<string, number>} */
  const result = {};
  for (let k = 0; k < ready.info.outputs.length; k++) result[ready.info.outputs[k]] = out[k];
  return Object.freeze(result);
}

/**
 * The call with numbers that have an uncertainty. The inputs count as independent.
 * Returns one record for each output: `{ value, stdDev, gradient }`, with `value` and `stdDev` null
 * when the output is unavailable. The array has the properties `warnings` (texts, each also given
 * to console.warn) and `unavailable` (output name to reason).
 * @param {PsyExports} exports
 * @param {string} name
 * @param {string} variant
 * @param {{ info: FunctionInfo, variantCode: number, values: number[], spreads: number[] | null }} ready
 * @returns {any}
 */
function invokeU(exports, name, variant, ready) {
  const info = ready.info;
  const n = info.inputs.length;
  const call = /** @type {(index: number, variant: number) => number} */ (exports.psy_call_u);
  const args = new Float64Array(exports.memory.buffer, exports.psy_args_ptr(), 8);
  const std = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_std_ptr)(), 8);
  for (let k = 0; k < n; k++) {
    args[k] = ready.values[k];
    std[k] = ready.spreads === null ? 0 : ready.spreads[k];
  }
  const code = call(info.index, ready.variantCode);
  if (code !== CODE.OK) {
    if (code === 6 || code === 8) {
      const kind = utf8(exports.memory.buffer, exports.psy_error_kind(), exports.psy_error_kind_len());
      const input = utf8(exports.memory.buffer, exports.psy_error_input(), exports.psy_error_input_len());
      if (code === 6) {
        throw new PsychroError(code, kind, input, name, variant, "std_dev of input " + input + " is negative, infinite or NaN");
      }
      throw new PsychroError(code, kind, "", name, variant, "no output is available: " + input);
    }
    fail(exports, code, name, variant);
  }
  const value = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_value_ptr)(), 8);
  const sd = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_std_ptr)(), 8);
  const note = new Int32Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_note_ptr)(), 8);
  const grad = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_grad_ptr)(), 64);
  const textPtr = /** @type {(k: number) => number} */ (exports.psy_u_text);
  const textLen = /** @type {(k: number) => number} */ (exports.psy_u_text_len);
  /** @type {any[]} */
  const records = [];
  /** @type {string[]} */
  const warnings = [];
  /** @type {Record<string, string>} */
  const unavailable = {};
  for (let k = 0; k < info.outputs.length; k++) {
    const text = utf8(exports.memory.buffer, textPtr(k), textLen(k));
    if (note[k] === 2) {
      unavailable[info.outputs[k]] = text;
      records.push(Object.freeze({ value: null, stdDev: null, gradient: Object.freeze(info.inputs.map(() => null)) }));
      continue;
    }
    if (note[k] === 1) warnings.push("near_limit: " + (text === "" ? "formula seam" : text) + " (" + info.outputs[k] + ")");
    records.push(Object.freeze({
      value: value[k],
      stdDev: sd[k],
      gradient: Object.freeze(Array.from(grad.slice(k * 8, k * 8 + n))),
    }));
  }
  for (const w of warnings) console.warn(name + ": " + w);
  return Object.freeze(Object.assign(records, { warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable) }));
}

/**
 * Positional f64 members, grouped by unit system, in metadata field order.
 * @param {PsyExports} exports
 * @param {Readonly<Record<string, FunctionInfo>>} functions
 * @returns {Readonly<Record<string, Readonly<Record<string, (...args: number[]) => number | readonly number[]>> >>}
 */
function members64(exports, functions) {
  /** @type {Record<string, Readonly<Record<string, (...args: number[]) => number | readonly number[]>>>} */
  const units = {};
  for (const variant of ["si", "ip"]) {
    /** @type {Record<string, (...args: number[]) => number | readonly number[]>} */
    const members = {};
    for (const info of Object.values(functions)) {
      if (!info.variants.includes(variant)) continue;
      members[info.name] = (...args) => {
        if (args.length !== info.inputs.length) throw new TypeError("wrong input count for " + info.name);
        const inputs = Object.fromEntries(info.inputs.map((name, i) => [name, args[i]]));
        const output = invoke(exports, functions, info.name, variant, inputs, false);
        if (Array.isArray(output)) {
          // Numbers with an uncertainty: one record for a single output, else the array of records.
          return info.outputs.length === 1
            ? Object.freeze({ ...output[0], warnings: output.warnings, unavailable: output.unavailable })
            : output;
        }
        const values = info.outputs.map((name) => output[name]);
        return values.length === 1 ? values[0] : Object.freeze(values);
      };
    }
    units[variant] = Object.freeze(members);
  }
  return Object.freeze(units);
}

/**
 * The comfort table or the process table of the module: `prefix` is "comfort" or "process".
 * Each member takes the inputs in the order of the C signature and gives one number, or an array
 * of numbers when the function has several outputs. The comfort members have no unit variant; the
 * process members are grouped as `si` and `ip` with the name that has no suffix.
 * @param {PsyExports} exports
 * @param {string} prefix
 * @returns {Readonly<Record<string, any>>}
 */
function tableMembers(exports, prefix) {
  const e = /** @type {Record<string, (...a: number[]) => number>} */ (/** @type {unknown} */ (exports));
  const count = e["psy_" + prefix + "_count"]();
  const listed = prefix === "process";
  /** @type {Record<string, any>} */
  const flat = {};
  /** @type {Record<string, Record<string, any>>} */
  const grouped = { si: {}, ip: {} };
  for (let i = 0; i < count; i++) {
    const full = utf8(exports.memory.buffer, e["psy_" + prefix + "_name"](i), e["psy_" + prefix + "_name_len"](i));
    const inputs = [];
    for (let k = 0; k < e["psy_" + prefix + "_input_count"](i); k++) {
      inputs.push(utf8(exports.memory.buffer, e["psy_" + prefix + "_input_name"](i, k), e["psy_" + prefix + "_input_name_len"](i, k)));
    }
    const outputs = [];
    const outputCount = listed ? e.psy_process_output_count(i) : 1;
    for (let k = 0; k < outputCount; k++) {
      outputs.push(listed ? utf8(exports.memory.buffer, e.psy_process_output_name(i, k), e.psy_process_output_name_len(i, k)) : "value");
    }
    const unit = listed ? full.slice(full.lastIndexOf("_") + 1) : "";
    const name = listed ? full.slice(0, full.lastIndexOf("_")) : full;
    /** @type {(...args: number[]) => number | readonly number[]} */
    const member = (...args) => {
      if (args.length !== inputs.length) throw new TypeError("wrong input count for " + name);
      for (const a of args) if (typeof a !== "number") throw new TypeError("input of " + name + " is not a number");
      const slots = new Float64Array(exports.memory.buffer, exports.psy_args_ptr(), 8);
      for (let k = 0; k < args.length; k++) slots[k] = args[k];
      const code = e["psy_" + prefix + "_call"](i);
      if (code !== CODE.OK) fail(exports, code, name, unit);
      const out = new Float64Array(exports.memory.buffer, exports.psy_out_ptr(), 8);
      return outputs.length === 1 ? out[0] : Object.freeze(Array.from(out.slice(0, outputs.length)));
    };
    if (listed) grouped[unit][name] = member;
    else flat[name] = member;
  }
  if (!listed) return Object.freeze(flat);
  return Object.freeze({ si: Object.freeze(grouped.si), ip: Object.freeze(grouped.ip) });
}

/**
 * The comfort indices and air processes with an uncertainty (table `cu` of the module). Each member
 * takes one input for each name of the C signature: a number or `{ value, stdDev }` for a measured
 * input, and a plain number for `fit_uncertainty` and `pressure`. A function with one output gives
 * `{ value, stdDev }`; `mix_streams_u` and `coil_loads_u` give an object with one such record for
 * each output (`fog` is 1 or 0 with a standard deviation of 0). A bad input throws a PsychroError.
 * @param {PsyExports} exports
 * @returns {Readonly<Record<string, any>>}
 */
function tableU(exports) {
  const e = /** @type {Record<string, (...a: number[]) => number>} */ (/** @type {unknown} */ (exports));
  const count = e.psy_cu_count();
  /** @type {Record<string, any>} */
  const members = {};
  for (let i = 0; i < count; i++) {
    const name = utf8(exports.memory.buffer, e.psy_cu_name(i), e.psy_cu_name_len(i));
    /** @type {string[]} */
    const inputs = [];
    for (let k = 0; k < e.psy_cu_input_count(i); k++) {
      inputs.push(utf8(exports.memory.buffer, e.psy_cu_input_name(i, k), e.psy_cu_input_name_len(i, k)));
    }
    /** @type {string[]} */
    const outputs = [];
    for (let k = 0; k < e.psy_cu_output_count(i); k++) {
      outputs.push(utf8(exports.memory.buffer, e.psy_cu_output_name(i, k), e.psy_cu_output_name_len(i, k)));
    }
    members[name] = (/** @type {any[]} */ ...args) => {
      if (args.length !== inputs.length) throw new TypeError("wrong input count for " + name);
      const slots = new Float64Array(exports.memory.buffer, exports.psy_args_ptr(), 8);
      const std = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_std_ptr)(), 8);
      args.forEach((a, k) => {
        const plain = inputs[k] === "fit_uncertainty" || inputs[k] === "pressure";
        if (!plain && typeof a === "object" && a !== null) {
          slots[k] = Number(a.value);
          std[k] = a.stdDev === undefined ? 0 : Number(a.stdDev);
        } else if (typeof a === "number") {
          slots[k] = a;
          std[k] = 0;
        } else {
          throw new TypeError("input " + inputs[k] + " of " + name + " is not a number");
        }
      });
      const code = e.psy_cu_call(i);
      if (code !== CODE.OK) {
        const kind = utf8(exports.memory.buffer, exports.psy_error_kind(), exports.psy_error_kind_len());
        const input = utf8(exports.memory.buffer, exports.psy_error_input(), exports.psy_error_input_len());
        if (code === 6) throw new PsychroError(code, kind, input, name, "", "std_dev of input " + input + " is negative, infinite or NaN");
        fail(exports, code, name, "");
      }
      const value = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_value_ptr)(), 8);
      const sd = new Float64Array(exports.memory.buffer, /** @type {() => number} */ (exports.psy_u_std_ptr)(), 8);
      const records = outputs.map((_, k) => Object.freeze({ value: value[k], stdDev: sd[k] }));
      if (records.length === 1) return records[0];
      return Object.freeze(Object.fromEntries(outputs.map((o, k) => [o, records[k]])));
    };
  }
  return Object.freeze(members);
}

/**
 * The state of moist air from the dry-bulb temperature, one more value and the pressure.
 * Exactly one of `rel_hum` (fraction), `t_dew_point` (degC) or `t_wet_bulb` (degC) is given.
 * @param {PsyExports} exports
 * @param {{ t_dry_bulb: number, pressure: number, rel_hum?: number, t_dew_point?: number, t_wet_bulb?: number }} input
 * @returns {Readonly<Record<string, number>>}
 */
function airState(exports, input) {
  if (typeof input !== "object" || input === null) throw new TypeError("air_state takes one object");
  const e = /** @type {Record<string, any>} */ (/** @type {unknown} */ (exports));
  const kinds = ["rel_hum", "t_dew_point", "t_wet_bulb"];
  const given = kinds.filter((k) => /** @type {Record<string, unknown>} */ (input)[k] !== undefined);
  if (given.length !== 1) throw new TypeError("air_state needs exactly one of rel_hum, t_dew_point, t_wet_bulb");
  const second = /** @type {unknown} */ (/** @type {Record<string, unknown>} */ (input)[given[0]]);
  for (const [k, v] of [["t_dry_bulb", input.t_dry_bulb], [given[0], second], ["pressure", input.pressure]]) {
    if (typeof v !== "number") throw new TypeError("input " + k + " of air_state is not a number");
  }
  const slots = new Float64Array(exports.memory.buffer, exports.psy_args_ptr(), 8);
  slots[0] = input.t_dry_bulb;
  slots[1] = /** @type {number} */ (second);
  slots[2] = input.pressure;
  const code = e.psy_air_state_call(kinds.indexOf(given[0]));
  if (code !== CODE.OK) fail(exports, code, "air_state", "si");
  const n = e.psy_air_state_count();
  const out = new Float64Array(exports.memory.buffer, e.psy_air_state_ptr(), n);
  /** @type {Record<string, number>} */
  const result = {};
  for (let k = 0; k < n; k++) {
    result[utf8(exports.memory.buffer, e.psy_air_state_name(k), e.psy_air_state_name_len(k))] = out[k];
  }
  return Object.freeze(result);
}

const bulkNames = ["moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio",
  "moist_air_volume", "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres"];

/** Owned native statistics. Use the loaded module's statistics(options) factory. */
class BulkStatistics {
  /** @param {PsyExports} exports @param {import("./psychro.js").BulkOptions} options */
  constructor(exports, options = {}) {
    this.exports = exports;
    this.options = { ...options, limits: Array.from(options.limits ?? []),
      histogram: options.histogram == null ? null : [...options.histogram],
      groups: options.groups == null ? null : Array.from(options.groups) };
    const { summary = false, limits = [], histogram = null, groups = null, nGroups = 0 } = this.options;
    if (limits.length > 8 || !Number.isInteger(nGroups) || nGroups < 0 || nGroups > 64 ||
        (groups !== null && nGroups === 0) ||
        (histogram !== null && (histogram.length !== 3 || !Number.isInteger(histogram[2]) || histogram[2] < 1 || histogram[2] > 256))) {
      throw new PsychroError(11, "bad_option", "", "bulk", "");
    }
    /** @type {number} */
    this.handle = this.transfer(0, [Number(summary), limits.length, histogram?.[2] ?? 0, nGroups,
      histogram?.[0] ?? 0, histogram?.[1] ?? 0, ...limits, ...(groups ?? [])]);
  }

  /** @param {number} action @param {number[]} data @param {number} [op] @param {number} [unit] @param {number} [first]
   * @returns {number} */
  transfer(action, data, op = 0, unit = 0, first = 0) {
    const e = /** @type {any} */ (this.exports);
    if (action !== 0 && this.handle === 0) throw new PsychroError(11, "bad_option", "closed statistics", "bulk", "");
    const ptr = e.psy_bulk_buffer(data.length);
    new Float64Array(e.memory.buffer, ptr, data.length).set(data);
    const code = e.psy_bulk(action, this.handle ?? 0, op, unit, BigInt(first));
    if (code < 0) throw new PsychroError(-code, "bad_option", "", "bulk", "");
    return code;
  }

  /** Copy the named statistics fields. */
  result() {
    this.transfer(3, []);
    const e = /** @type {any} */ (this.exports);
    const { limits = [], histogram = null, nGroups = 0 } = this.options;
    const length = 10 + limits.length * 2 + (histogram?.[2] ?? 0) + nGroups * 8;
    const data = Array.from(new Float64Array(e.memory.buffer, e.psy_bulk_buffer(0), length));
    const fields = ["count", "failed", "mean", "std_dev", "min", "min_row", "max", "max_row"];
    const summary = Object.fromEntries(fields.map((name, i) => [name, data[i]]));
    let offset = 8;
    const below = [], at_or_above = [];
    for (let i = 0; i < limits.length; i++) { below.push(data[offset++]); at_or_above.push(data[offset++]); }
    const counts = data.slice(offset, offset + (histogram?.[2] ?? 0));
    offset += counts.length;
    const hist_below = data[offset++], hist_above = data[offset++];
    const groups = Array.from({ length: nGroups }, () => Object.fromEntries(fields.map(name => [name, data[offset++]])));
    return { summary, limits: [...limits], below, at_or_above, low: histogram?.[0] ?? 0,
      high: histogram?.[1] ?? 0, counts, hist_below, hist_above, groups };
  }

  /** Merge a completed part from this same wasm instance. @param {BulkStatistics} other */
  merge(other) {
    if (!(other instanceof BulkStatistics) || other.exports !== this.exports || other.handle === 0) {
      throw new PsychroError(11, "bad_option", "statistics instance", "bulk", "");
    }
    this.transfer(2, [], other.handle);
    return this;
  }

  /** Release native storage. */
  close() {
    if (this.handle !== 0) { this.transfer(4, []); this.handle = 0; }
  }
}

/**
 * @param {PsyExports} exports @param {Readonly<Record<string, FunctionInfo>>} functions
 * @param {string} name @param {string} variant
 * @param {Record<string, ArrayLike<number>>} inputs
 * @param {import("./psychro.js").BulkCallOptions} options
 */
function bulkCall(exports, functions, name, variant, inputs, options = {}) {
  const op = bulkNames.indexOf(name), info = functions[name];
  if (op < 0 || info === undefined) throw new TypeError("unknown bulk function " + name);
  if (variant !== "si" && variant !== "ip") throw new TypeError('variant must be "si" or "ip"');
  const first = options.firstRow ?? 0;
  if (!Number.isSafeInteger(first) || first < 0) throw new PsychroError(11, "bad_option", "firstRow", name, variant);
  const columns = info.inputs.map(key => inputs[key]);
  const n = columns[0]?.length;
  if (!Number.isSafeInteger(n) || n < 0 || !Number.isSafeInteger(first + n) ||
      columns.some(column => column == null || column.length !== n) || Object.keys(inputs).length !== columns.length) {
    throw new PsychroError(11, "bad_option", "input lengths", name, variant);
  }
  const stats = /** @type {any} */ (options.stats ?? new BulkStatistics(exports, options));
  const owns = options.stats === undefined;
  if (stats.exports !== exports) throw new PsychroError(11, "bad_option", "statistics instance", name, variant);
  try {
    const store = options.values !== false;
    const data = [n, Number(store)];
    for (const column of columns) {
      for (let i = 0; i < n; i++) {
        if (typeof column[i] !== "number") throw new TypeError("bulk inputs must be numbers");
        data.push(column[i]);
      }
    }
    stats.transfer(1, data, op, variant === "ip" ? 1 : 0, first);
    const e = /** @type {any} */ (exports);
    const output = store ? new Float64Array(e.memory.buffer, e.psy_bulk_buffer(0), 2 * n).slice() : [];
    return { code: 0, values: store ? Float64Array.from(output.slice(0, n)) : null,
      status: store ? Int32Array.from(output.slice(n)) : null, stats: stats.result() };
  } finally { if (owns) stats.close(); }
}

/**
 * @param {WebAssembly.Instance} instance
 * @returns {object}
 */
function wrap(instance) {
  const exports = /** @type {PsyExports} */ (/** @type {unknown} */ (instance.exports));
  const described = describe(exports);
  return withForms(Object.freeze({
    f64: members64(exports, described.functions),
    /** @param {import("./psychro.js").BulkOptions} [options] */
    statistics: (options = {}) => new BulkStatistics(exports, options),
    /** @param {string} name @param {string} variant @param {Record<string, ArrayLike<number>>} inputs
     * @param {import("./psychro.js").BulkCallOptions} [options] */
    bulk: (name, variant, inputs, options = {}) => bulkCall(exports, described.functions, name, variant, inputs, options),
    comfort: tableMembers(exports, "comfort"),
    process: tableMembers(exports, "process"),
    air_state: (/** @type {Parameters<typeof airState>[1]} */ input) => airState(exports, input),
    uncertain: tableU(exports),
    exports: exports,
    names: described.names,
    functions: described.functions,
    /**
     * @param {string} name
     * @param {string} variant
     * @returns {boolean}
     */
    has: function (name, variant) {
      const info = described.functions[name];
      return info !== undefined && info.variants.indexOf(variant) !== -1;
    },
    /**
     * @param {string} name
     * @param {string} variant
     * @param {unknown} inputs
     * @returns {Readonly<Record<string, number>>}
     */
    call: function (name, variant, inputs) {
      return invoke(exports, described.functions, name, variant, inputs, false);
    },
    /**
     * @param {string} name
     * @param {string} variant
     * @param {unknown} inputs
     * @returns {Readonly<Record<string, number>>}
     */
    call32: function (name, variant, inputs) {
      return invoke(exports, described.functions, name, variant, inputs, true);
    },
  }));
}

// Bytes of the psychro.wasm file packaged next to this file.
// Node reads the file; a browser fetches it.
/** @returns {Promise<BufferSource>} */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const nodeProcess = /** @type {{ versions?: { node?: string } } | undefined} */ (
    Reflect.get(globalThis, "process")
  );
  if (url.protocol === "file:" && typeof nodeProcess === "object" && nodeProcess.versions && nodeProcess.versions.node) {
    const { readFile } = /** @type {{ readFile: (path: string) => Promise<Uint8Array<ArrayBuffer>> }} */ (
      await import(NODE_FS_PROMISES)
    );
    const { fileURLToPath } = /** @type {{ fileURLToPath: (url: URL) => string }} */ (
      await import(NODE_URL)
    );
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error("cannot fetch " + url.href + ": HTTP " + response.status);
  return response.arrayBuffer();
}

const WASM_FILE = "./psychro.wasm";
// Node built-in modules, imported only under Node. The names are constants so the
// type check needs no Node type declarations.
const NODE_FS_PROMISES = "node:fs/promises";
const NODE_URL = "node:url";

/**
 * Instantiate `source` with an empty import object.
 * `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`.
 * With no argument, load the psychro.wasm file packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<object>} Frozen `{ exports, names, functions, has, call, call32 }`.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  return wrap(instance);
}
