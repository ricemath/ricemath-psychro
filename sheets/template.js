/**
 * ricemath psychro, Google Sheets pilot. One script file; no add-on.
 * Built by sheets/build.mjs: the wasm module is stored below as base64 text.
 */

var RM_PSY_WASM_B64_ = '__WASM_BASE64__';
var RM_PSY_EXPECTED_ = '__EXPECTED_HEX__';
var RM_PSY_WASM_BYTES_ = __WASM_BYTES__;
var RM_PSY_FILE_BYTES_ = '__FILE_BYTES__';
var RM_PSY_NAME_ = 'RM_HUM_RATIO_FROM_REL_HUM';
var RM_PSY_ENGINE_ = null;
var RM_PSY_FAILED_ = false;
var RM_PSY_INDEX_ = -1;
var RM_PSY_ABC_ = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

/** Decode base64 text into a Uint8Array. */
function RM_PSY_decode_(text) {
  var map = {};
  for (var i = 0; i < 64; i++) map[RM_PSY_ABC_.charAt(i)] = i;
  var pad = text.charAt(text.length - 1) === '=' ? (text.charAt(text.length - 2) === '=' ? 2 : 1) : 0;
  var out = new Uint8Array(text.length / 4 * 3 - pad);
  var o = 0;
  for (var p = 0; p < text.length; p += 4) {
    var n = (map[text.charAt(p)] << 18) | (map[text.charAt(p + 1)] << 12) |
      ((map[text.charAt(p + 2)] || 0) << 6) | (map[text.charAt(p + 3)] || 0);
    if (o < out.length) out[o++] = (n >> 16) & 255;
    if (o < out.length) out[o++] = (n >> 8) & 255;
    if (o < out.length) out[o++] = n & 255;
  }
  return out;
}

/** Start a new instance of the module. Returns its exports. */
function RM_PSY_make_() {
  var bytes = RM_PSY_decode_(RM_PSY_WASM_B64_);
  return new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
}

/** ASCII text at a pointer, up to the first zero byte. */
function RM_PSY_read_(ex, pointer, length) {
  var b = new Uint8Array(ex.memory.buffer, pointer, length);
  var s = '';
  for (var i = 0; i < b.length && b[i] !== 0; i++) s += String.fromCharCode(b[i]);
  return s;
}

/** The started engine, or an Error with the plain sentence. */
function RM_PSY_engine_() {
  if (RM_PSY_ENGINE_) return RM_PSY_ENGINE_;
  if (!RM_PSY_FAILED_) {
    try {
      var ex = RM_PSY_make_();
      for (var i = 0; i < ex.psy_function_count(); i++) {
        if (RM_PSY_read_(ex, ex.psy_function_name(i), ex.psy_function_name_len(i)) === 'hum_ratio_from_rel_hum') RM_PSY_INDEX_ = i;
      }
      if (RM_PSY_INDEX_ < 0) throw new Error('function missing');
      RM_PSY_ENGINE_ = ex;
      return ex;
    } catch (err) {
      RM_PSY_FAILED_ = true;
    }
  }
  throw new Error(RM_PSY_NAME_ + ': the ricemath engine did not load in this spreadsheet.');
}

/** One calculation in SI. Throws an Error on an engine fault. */
function RM_PSY_calc_(ex, t, r, q, where) {
  new Float64Array(ex.memory.buffer, ex.psy_args_ptr(), 3).set([t, r, q]);
  var s = ex.psy_call(RM_PSY_INDEX_, 0);
  if (s) {
    var kind = RM_PSY_read_(ex, ex.psy_error_kind(), ex.psy_error_kind_len());
    var input = RM_PSY_read_(ex, ex.psy_error_input(), ex.psy_error_input_len());
    throw new Error(RM_PSY_NAME_ + ': ' + (input || 'an argument') + ' is not valid (' + kind + ')' + where + '.');
  }
  return new Float64Array(ex.memory.buffer, ex.psy_out_ptr(), 1)[0];
}

/** Text of a value for a message. */
function RM_PSY_show_(v) {
  return typeof v === 'string' ? '"' + v + '"' : String(v);
}

/** Check one cell. low and high may be null; open means low itself is not allowed. */
function RM_PSY_check_(name, v, low, high, open, unit, where) {
  var rule = open ? 'it must be more than ' + low + unit : 'it must be from ' + low + ' to ' + high + unit;
  if (v === '' || v === null || v === undefined) {
    throw new Error(RM_PSY_NAME_ + ': ' + name + where + ' is empty; ' + rule + '.');
  }
  if (typeof v !== 'number') {
    throw new Error(RM_PSY_NAME_ + ': ' + name + where + ' is ' + RM_PSY_show_(v) + ', which is not a number; ' + rule + '.');
  }
  if (v !== v || v === Infinity || v === -Infinity || (open ? !(v > low) : (v < low || v > high))) {
    throw new Error(RM_PSY_NAME_ + ': ' + name + where + ' is ' + v + '; ' + rule + '.');
  }
}

/** Shape of an argument: null for one cell, else [rows, columns]. */
function RM_PSY_shape_(a, name) {
  if (!Array.isArray(a)) return null;
  var cols = Array.isArray(a[0]) ? a[0].length : -1;
  for (var i = 0; i < a.length; i++) {
    if (!Array.isArray(a[i]) || a[i].length !== cols) {
      throw new Error(RM_PSY_NAME_ + ': ' + name + ' is not a plain range of rows and columns.');
    }
  }
  return [a.length, cols];
}

/** Value of cell (i, j) of an argument that is a cell or a range. */
function RM_PSY_cell_(a, shape, i, j) {
  return shape ? a[i][j] : a;
}

/**
 * Humidity ratio from dry bulb temperature, relative humidity and pressure (SI).
 *
 * @param {number|number[][]} t_dry_bulb Dry bulb temperature in degC, from -100 to 200.
 * @param {number|number[][]} rel_hum Relative humidity, from 0 to 1.
 * @param {number|number[][]} pressure Pressure in Pa, more than 0.
 * @return {number|number[][]} Humidity ratio in kg of water for 1 kg of dry air.
 * @customfunction
 * @example =RM_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325) gives 0.00988104369074959
 */
function RM_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure) {
  var ex = RM_PSY_engine_();
  var args = [t_dry_bulb, rel_hum, pressure];
  var names = ['t_dry_bulb', 'rel_hum', 'pressure'];
  var shapes = [], shape = null, k;
  for (k = 0; k < 3; k++) {
    shapes[k] = RM_PSY_shape_(args[k], names[k]);
    if (shapes[k]) {
      if (shape && (shape[0] !== shapes[k][0] || shape[1] !== shapes[k][1])) {
        throw new Error(RM_PSY_NAME_ + ': the ranges have different shapes (' + shape[0] + ' by ' + shape[1] +
          ' and ' + shapes[k][0] + ' by ' + shapes[k][1] + '); all ranges in one call must have the same shape.');
      }
      shape = shapes[k];
    }
  }
  var rows = shape ? shape[0] : 1, cols = shape ? shape[1] : 1;
  var out = [];
  for (var i = 0; i < rows; i++) {
    var line = [];
    for (var j = 0; j < cols; j++) {
      var v = [];
      for (k = 0; k < 3; k++) {
        var where = shapes[k] ? ' (row ' + (i + 1) + ', column ' + (j + 1) + ')' : '';
        v[k] = RM_PSY_cell_(args[k], shapes[k], i, j);
        if (k === 0) RM_PSY_check_(names[k], v[k], -100, 200, false, ' degC', where);
        else if (k === 1) RM_PSY_check_(names[k], v[k], 0, 1, false, '', where);
        else RM_PSY_check_(names[k], v[k], 0, 0, true, ' Pa', where);
      }
      line.push(RM_PSY_calc_(ex, v[0], v[1], v[2], shape ? ' (row ' + (i + 1) + ', column ' + (j + 1) + ')' : ''));
    }
    out.push(line);
  }
  return shape ? out : out[0][0];
}

/** Input of fixed case n, from 0 to 199. */
function RM_PSY_case_(n) {
  return [-90 + n * 1.45, (n % 21) / 20, 30000 + n * 3500];
}

/** 16 hexadecimal digits of the bits of a number. */
function RM_PSY_hex_(x) {
  var u = new Uint32Array(new Float64Array([x]).buffer);
  var h = function (w) { return ('00000000' + w.toString(16)).slice(-8); };
  return h(u[1]) + h(u[0]);
}

/**
 * Test table for the owner: two columns, seven lines.
 *
 * @return {string[][]} Table of name and value.
 * @customfunction
 */
function RM_PSYCHRO_TEST() {
  var now = function () { return new Date().getTime(); };
  var t0 = now();
  var ex = RM_PSY_make_();
  var startMs = now() - t0;
  RM_PSY_engine_();
  ex = RM_PSY_ENGINE_;
  t0 = now();
  for (var i = 0; i < 1000; i++) {
    var c = RM_PSY_case_(i % 200);
    RM_PSY_calc_(ex, c[0], c[1], c[2], '');
  }
  var thousandMs = now() - t0;
  var bad = 0;
  for (var n = 0; n < 200; n++) {
    var d = RM_PSY_case_(n);
    if (RM_PSY_hex_(RM_PSY_calc_(ex, d[0], d[1], d[2], '')) !== RM_PSY_EXPECTED_.substr(n * 16, 16)) bad++;
  }
  return [
    ['typeof WebAssembly', typeof WebAssembly],
    ['typeof WebAssembly.Module', typeof WebAssembly === 'undefined' ? 'undefined' : typeof WebAssembly.Module],
    ['typeof ' + 'Text' + 'Encoder', typeof globalThis['Text' + 'Encoder']],
    ['milliseconds of the first call (engine start)', startMs],
    ['milliseconds of 1000 values', thousandMs],
    ['cases of 200 that differ in a bit', bad],
    ['file size in bytes', Number(RM_PSY_FILE_BYTES_)]
  ];
}

/**
 * Wait, then return the seconds. Finds the time limit of a custom function.
 *
 * @param {number} seconds Seconds to wait.
 * @return {number} The seconds.
 * @customfunction
 */
function RM_PSYCHRO_TEST_DELAY(seconds) {
  if (typeof seconds !== 'number' || !(seconds >= 0)) {
    throw new Error('RM_PSYCHRO_TEST_DELAY: seconds is ' + RM_PSY_show_(seconds) + '; it must be a number of 0 or more.');
  }
  Utilities.sleep(seconds * 1000);
  return seconds;
}
