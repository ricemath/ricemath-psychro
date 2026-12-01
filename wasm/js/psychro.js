/* ES module over the ricemath-psychro WebAssembly exports.
 * Pass the module bytes to load. This file does not fetch them.
 * The calculator pages keep tools/docsgen/assets/psychro.js.
 */
"use strict";

const textDecoder = new TextDecoder();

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
  name = "PsychroError";

  /**
   * @param {number} code
   * @param {string} kind
   * @param {string} input
   * @param {string} fn
   * @param {string} variant
   */
  constructor(code, kind, input, fn, variant) {
    super(input !== "" ? `${fn} (${variant}): ${kind} on input ${input}` : `${fn} (${variant}): ${kind}`);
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
 * @param {WebAssembly.Exports} exports
 * @returns {{ names: readonly string[], functions: Readonly<Record<string, object>> }}
 */
function describe(exports) {
  const count = exports.psy_function_count();
  const names = [];
  /** @type {Record<string, object>} */
  const functions = {};
  for (let i = 0; i < count; i++) {
    const buffer = exports.memory.buffer;
    const name = utf8(buffer, exports.psy_function_name(i), exports.psy_function_name_len(i));
    const inputs = [];
    const inputCount = exports.psy_input_count(i);
    for (let k = 0; k < inputCount; k++) {
      inputs.push(utf8(exports.memory.buffer, exports.psy_input_name(i, k), exports.psy_input_name_len(i, k)));
    }
    const outputs = [];
    const outputCount = exports.psy_output_count(i);
    for (let k = 0; k < outputCount; k++) {
      outputs.push(utf8(exports.memory.buffer, exports.psy_output_name(i, k), exports.psy_output_name_len(i, k)));
    }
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
 * Reject a call that must not reach an export.
 * @param {Readonly<Record<string, { index: number, name: string, inputs: readonly string[], outputs: readonly string[] }>>} functions
 * @param {string} name
 * @param {string} variant
 * @param {object} inputs
 */
function resolve(functions, name, variant, inputs) {
  const info = functions[name];
  if (info === undefined) throw new TypeError("unknown function " + name);
  if (variant !== "si" && variant !== "ip") throw new TypeError('variant must be "si" or "ip"');
  if (inputs === null || typeof inputs !== "object") throw new TypeError("inputs must be an object");
  for (let k = 0; k < info.inputs.length; k++) {
    if (!Object.hasOwn(inputs, info.inputs[k])) throw new TypeError("missing input " + info.inputs[k]);
  }
  const keys = Object.keys(inputs);
  for (let k = 0; k < keys.length; k++) {
    if (info.inputs.indexOf(keys[k]) < 0) throw new TypeError("unknown input " + keys[k]);
  }
  const values = [];
  for (let k = 0; k < info.inputs.length; k++) {
    const value = inputs[info.inputs[k]];
    if (typeof value !== "number") throw new TypeError("input " + info.inputs[k] + " is not a number");
    values.push(value);
  }
  return { info: info, variantCode: variant === "ip" ? 1 : 0, values: values };
}

/**
 * @param {WebAssembly.Exports} exports
 * @param {number} code
 * @param {string} name
 * @param {string} variant
 * @returns {never}
 */
function fail(exports, code, name, variant) {
  let kind;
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

/**
 * A new typed-array view each call: instantiation can grow `memory`.
 * A Float32Array store rounds each input the way `Math.fround` does.
 * @param {WebAssembly.Exports} exports
 * @param {ReturnType<typeof describe>["functions"]} functions
 * @param {string} name
 * @param {string} variant
 * @param {Record<string, number>} inputs
 * @param {boolean} f32
 */
function invoke(exports, functions, name, variant, inputs, f32) {
  const ready = resolve(functions, name, variant, inputs);
  const FloatArray = f32 ? Float32Array : Float64Array;
  const argsPtr = f32 ? exports.psy_args_ptr_f32() : exports.psy_args_ptr();
  const args = new FloatArray(exports.memory.buffer, argsPtr, 8);
  for (let k = 0; k < ready.values.length; k++) args[k] = ready.values[k];
  const code = f32
    ? exports[name + "_f32"](ready.variantCode)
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
 * @param {WebAssembly.Instance} instance
 */
function wrap(instance) {
  const exports = instance.exports;
  const described = describe(exports);
  return Object.freeze({
    exports: exports,
    names: described.names,
    functions: described.functions,
    has: function (name, variant) {
      const info = described.functions[name];
      return info !== undefined && info.variants.indexOf(variant) !== -1;
    },
    call: function (name, variant, inputs) {
      return invoke(exports, described.functions, name, variant, inputs, false);
    },
    call32: function (name, variant, inputs) {
      return invoke(exports, described.functions, name, variant, inputs, true);
    },
  });
}

/**
 * Instantiate `source` with an empty import object.
 * `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} source
 * @returns {Promise<{
 *   exports: WebAssembly.Exports,
 *   names: readonly string[],
 *   functions: Readonly<Record<string, object>>,
 *   has: (name: string, variant: string) => boolean,
 *   call: (name: string, variant: string, inputs: Record<string, number>) => Readonly<Record<string, number>>,
 *   call32: (name: string, variant: string, inputs: Record<string, number>) => Readonly<Record<string, number>>,
 * }>}
 */
export async function load(source) {
  const compiled = source instanceof WebAssembly.Module;
  const instantiated = await WebAssembly.instantiate(source, {});
  const instance = compiled ? instantiated : instantiated.instance;
  return wrap(instance);
}
