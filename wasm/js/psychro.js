/* ES module over the ricemath-psychro WebAssembly exports.
 * Pass the module bytes to load, or call load() with no argument to load the
 * psychro.wasm file packaged next to this file (npm package @ricemath/psychro).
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
    const message = input !== ""
      ? `${fn} (${variant}): ${kind} on input ${input}`
      : `${fn} (${variant}): ${kind}`;
    super(message);
    this.code = code;
    this.kind = kind;
    this.input = input;
    this.fn = fn;
    this.variant = variant;
  }
}

function utf8(buffer, ptr, len) {
  return textDecoder.decode(new Uint8Array(buffer, ptr, len));
}

function describe(exports) {
  const count = exports.psy_function_count();
  const names = [];
  const functions = {};
  for (let i = 0; i < count; i++) {
    const name = utf8(exports.memory.buffer, exports.psy_function_name(i), exports.psy_function_name_len(i));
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

// Throws TypeError before any export: unknown name, a variant other than "si" or "ip",
// a missing input, an extra input name, or a value that is not a number.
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

// A new typed-array view each call: the instance can grow `memory`.
// A Float32Array store rounds each input the way `Math.fround` does.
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
  const result = {};
  for (let k = 0; k < ready.info.outputs.length; k++) result[ready.info.outputs[k]] = out[k];
  return Object.freeze(result);
}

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

// Bytes of the psychro.wasm file packaged next to this file.
// Node reads the file; a browser fetches it.
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:" && typeof process === "object" && process.versions && process.versions.node) {
    const { readFile } = await import("node:fs/promises");
    const { fileURLToPath } = await import("node:url");
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error("cannot fetch " + url.href + ": HTTP " + response.status);
  return response.arrayBuffer();
}

const WASM_FILE = "./psychro.wasm";

/**
 * Instantiate `source` with an empty import object.
 * `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`.
 * With no argument, load the psychro.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<object>} Frozen `{ exports, names, functions, has, call, call32 }`.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const compiled = source instanceof WebAssembly.Module;
  const instantiated = await WebAssembly.instantiate(source, {});
  const instance = compiled ? instantiated : instantiated.instance;
  return wrap(instance);
}
