/* Loader for the ricemath-psychro WebAssembly module. Plain JavaScript, no dependency, no network.
 * Browser: window.RicemathPsychro.fromBase64(window.RICEMATH_PSYCHRO_WASM_B64)
 * Node:    require("./psychro.js").fromBytes(fs.readFileSync("ricemath_psychro_wasm.wasm"))
 * Both return a promise of { functions, has(name, variant), call(name, variant, inputs) }.
 * variant is "si" or "ip". call returns { ok: true, outputs } or { ok: false, code, kind, input }. */
(function (root) {
  "use strict";
  var dec = new TextDecoder("utf-8");

  function wrap(instance) {
    var ex = instance.exports;
    function str(ptr, len) {
      return dec.decode(new Uint8Array(ex.memory.buffer, ptr, len));
    }
    var functions = {};
    var n = ex.psy_function_count();
    for (var i = 0; i < n; i++) {
      var f = {
        index: i,
        name: str(ex.psy_function_name(i), ex.psy_function_name_len(i)),
        inputs: [],
        outputs: [],
        variants: [],
      };
      for (var k = 0; k < ex.psy_input_count(i); k++) {
        f.inputs.push(str(ex.psy_input_name(i, k), ex.psy_input_name_len(i, k)));
      }
      for (k = 0; k < ex.psy_output_count(i); k++) {
        f.outputs.push(str(ex.psy_output_name(i, k), ex.psy_output_name_len(i, k)));
      }
      if (ex.psy_has_variant(i, 0)) f.variants.push("si");
      if (ex.psy_has_variant(i, 1)) f.variants.push("ip");
      functions[f.name] = f;
    }
    return {
      functions: functions,
      has: function (name, variant) {
        return !!functions[name] && functions[name].variants.indexOf(variant) >= 0;
      },
      call: function (name, variant, inputs) {
        var f = functions[name];
        if (!f) throw new Error("no function " + name);
        var args = new Float64Array(ex.memory.buffer, ex.psy_args_ptr(), 8);
        f.inputs.forEach(function (input, k) {
          if (!(input in inputs)) throw new Error("missing input " + input);
          args[k] = inputs[input];
        });
        var code = ex.psy_call(f.index, variant === "ip" ? 1 : 0);
        if (code !== 0) {
          return {
            ok: false,
            code: code,
            kind: str(ex.psy_error_kind(), ex.psy_error_kind_len()),
            input: str(ex.psy_error_input(), ex.psy_error_input_len()),
          };
        }
        var out = new Float64Array(ex.memory.buffer, ex.psy_out_ptr(), 8);
        var outputs = {};
        f.outputs.forEach(function (o, k) {
          outputs[o] = out[k];
        });
        return { ok: true, outputs: outputs };
      },
    };
  }

  function fromBytes(bytes) {
    return WebAssembly.instantiate(bytes, {}).then(function (r) {
      return wrap(r.instance);
    });
  }

  function fromBase64(b64) {
    var bin = atob(b64);
    var bytes = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return fromBytes(bytes);
  }

  var api = { fromBytes: fromBytes, fromBase64: fromBase64 };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.RicemathPsychro = api;
})(typeof window !== "undefined" ? window : this);
