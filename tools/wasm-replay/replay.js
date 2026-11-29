#!/usr/bin/env node
/* Replays the fixture files through the wasm module with the tolerances of the Rust tests.
 *
 *   node tools/wasm-replay/replay.js [path/to/ricemath_psychro_wasm.wasm]
 *
 * Same rules as tests/common/replay.rs: tolerance per route from the spec (wasm/replay-config.json,
 * written by examples/validation_report.rs), measured bounds of the findings for the rows named
 * there, route T with the tolerance written on the row, routes I and U as in the Rust replay.
 * Exits 1 if one row fails or the row count is not the expected one. */
"use strict";
const fs = require("fs");
const path = require("path");
const { fromBytes } = require("../docsgen/assets/psychro.js");

const ROOT = path.resolve(__dirname, "..", "..");
const wasmPath =
  process.argv[2] ||
  path.join(ROOT, "target", "wasm32-unknown-unknown", "release", "ricemath_psychro_wasm.wasm");
const config = JSON.parse(fs.readFileSync(path.join(ROOT, "wasm", "replay-config.json"), "utf8"));
// The counts that the generator wrote (not typed by hand: finding J8 of docs/psy-8-review.md).
const TOTALS = JSON.parse(
  fs.readFileSync(path.join(ROOT, "tests", "fixtures", "measurements.json"), "utf8")
).totals;
const EXPECTED_ROWS = TOTALS.rows;
const EXPECTED_FILES = TOTALS.files;

// --- the error measures of tests/common/mod.rs ---
function scaleOf(q) {
  switch (q) {
    case "hum_ratio": case "specific_hum": case "sat_hum_ratio": return 1e-7;
    case "vapor_pressure_deficit": return 1e-9;
    case "t_dry_bulb": case "t_dew_point": case "t_wet_bulb": case "t_celsius": case "t_kelvin":
    case "t_fahrenheit": case "t_rankine": case "rel_hum": case "degree_of_saturation":
    case "sat_air_enthalpy": case "dry_air_enthalpy": case "moist_air_enthalpy": case "enthalpy":
    case "standard_atm_temperature": return 1.0;
    default: return 0.0;
  }
}
const POUND = 0.45359237, FOOT = 0.3048, INCH = 0.0254, G0 = 9.80665;
function dimOf(q) {
  switch (q) {
    case "t_dry_bulb": case "t_dew_point": case "t_wet_bulb": case "standard_atm_temperature": return "T";
    case "vap_pres": case "sat_vap_pres": case "pressure": case "vapor_pressure_deficit":
    case "station_pressure": case "sea_level_pressure": case "standard_atm_pressure": return "P";
    case "dry_air_volume": case "moist_air_volume": case "volume": return "V";
    case "dry_air_density": case "moist_air_density": return "D";
    default: return "S";
  }
}
function siToIp(q, v) {
  const paPerPsi = (POUND * G0) / (INCH * INCH);
  switch (dimOf(q)) {
    case "T": return (v * 9) / 5 + 32;
    case "P": return v / paPerPsi;
    case "V": return (v * POUND) / Math.pow(FOOT, 3);
    case "D": return (v * Math.pow(FOOT, 3)) / POUND;
    default: return v;
  }
}
function isSolverOutput(spec, q) {
  return spec.solver && (q === "t_dew_point" || q === "t_wet_bulb");
}
function measure(spec, variant, q, got, want) {
  const d = Math.abs(got - want);
  if (Number.isNaN(d)) return Infinity;
  if (isSolverOutput(spec, q)) return variant === "ip" ? (d * 5) / 9 : d;
  const den = Math.abs(want) + scaleOf(q);
  return den > 0 ? d / den : d;
}

function num(v) {
  return typeof v === "number" ? v : Number(v);
}
function numbers(obj) {
  const o = {};
  for (const k of Object.keys(obj)) o[k] = num(obj[k]);
  return o;
}

function readRows(file) {
  const lines = fs.readFileSync(file, "utf8").split("\n").filter((l) => l.trim());
  const header = JSON.parse(lines[0]);
  if (!header.header) throw new Error(file + ": first line is not a header");
  return lines.slice(1).map((l) => JSON.parse(l));
}

function main(psy) {
  const kinds = ["oracle", "psychrolib", "table", "coolprop"];
  let files = 0, rows = 0;
  const failures = [];
  const routes = {};
  const fx = path.join(ROOT, "tests", "fixtures");

  function callRow(variant, fn, inputs) {
    if (!psy.has(fn, variant)) throw new Error("no function " + fn + " for variant " + variant);
    return psy.call(fn, variant, inputs);
  }
  function tolOf(spec, route) {
    if (!(route in spec.tol)) throw new Error("no tolerance for route " + route);
    return spec.tol[route];
  }
  function checkError(row, got) {
    const kind = row.error.kind, input = row.error.input;
    if (got.ok) return "expected error " + kind + " on `" + input + "`, got values";
    if (got.kind === kind && got.input === input) return null;
    return "expected error " + kind + " on `" + input + "`, got " + got.kind + " on `" + got.input + "`";
  }
  function checkValues(spec, variant, expected, got, tol) {
    for (const name of Object.keys(expected)) {
      const have = got.outputs[name];
      if (have === undefined) return "no output `" + name + "`";
      const e = measure(spec, variant, name, have, expected[name]);
      if (!(e <= tol)) return "`" + name + "` is " + have + ", expected " + expected[name] + ", error " + e + " above " + tol;
    }
    return null;
  }
  function checkTable(row, got) {
    const expected = numbers(row.expected);
    for (const name of Object.keys(expected)) {
      const have = got.outputs[name], want = expected[name];
      if (have === undefined) return "no output `" + name + "`";
      const d = Math.abs(have - want);
      const t = row.tolerance;
      let ok;
      if (typeof t.rel === "number") ok = d <= t.rel * Math.abs(want);
      else if (typeof t.abs === "number") ok = d <= t.abs;
      else return "table row without a tolerance";
      if (!ok) return "`" + name + "` is " + have + ", table value " + want + ", tolerance " + JSON.stringify(t);
    }
    return null;
  }
  function checkRoundTrip(spec, variant, row, inputs) {
    const rt = row.round_trip;
    const first = callRow(variant, spec.name, inputs);
    if (!first.ok) return "unexpected error " + first.kind;
    const args = {};
    for (const k of Object.keys(rt.args)) {
      const v = rt.args[k];
      if (typeof v === "string" && v.startsWith("@")) {
        const out = v.slice(1);
        if (!(out in first.outputs)) return "no output `" + out + "` to pass on";
        args[k] = first.outputs[out];
      } else args[k] = num(v);
    }
    const second = callRow(variant, rt.via, args);
    if (!second.ok) return "unexpected error " + second.kind;
    const tol = tolOf(spec, "I");
    if (rt.relation === "reciprocal") {
      const a = Object.values(first.outputs)[0] , b = Object.values(second.outputs)[0];
      const e = Math.abs(a * b - 1);
      return e <= tol ? null : "product " + a + " * " + b + " differs from 1 by " + e + ", tolerance " + tol;
    }
    const got = second.outputs[rt.output];
    if (got === undefined) return "no output `" + rt.output + "`";
    const want = num(Object.values(rt.recovers)[0]);
    const viaSpec = config.functions[rt.via];
    const measuredBy = spec.solver ? spec : Object.assign({ name: rt.via }, viaSpec);
    const e = measure(measuredBy, variant, rt.output, got, want);
    return e <= tol ? null : "round trip through `" + rt.via + "` gives " + got + ", start value " + want + ", error " + e + " above " + tol;
  }
  function checkUnits(spec, row, inputs) {
    const ipInputs = numbers(row.ip.inputs);
    const si = callRow("si", spec.name, inputs), ip = callRow("ip", spec.name, ipInputs);
    if (!si.ok || !ip.ok) return "unexpected error";
    const tol = tolOf(spec, "U");
    for (const name of Object.keys(ip.outputs)) {
      const converted = siToIp(name, si.outputs[name]);
      const d = Math.abs(converted - ip.outputs[name]);
      const e = dimOf(name) === "T" ? (d * 5) / 9 : converted !== 0 ? d / Math.abs(converted) : d;
      if (!(e <= tol)) return "`" + name + "`: SI gives " + converted + " in IP units, IP gives " + ip.outputs[name] + ", difference " + e + " above " + tol;
    }
    return null;
  }

  for (const kind of kinds) {
    const dir = path.join(fx, kind);
    for (const f of fs.readdirSync(dir).filter((n) => n.endsWith(".jsonl")).sort()) {
      const fn = f.replace(/\.jsonl$/, "");
      const spec = Object.assign({ name: fn }, config.functions[fn]);
      files++;
      for (const row of readRows(path.join(dir, f))) {
        rows++;
        const route = row.route;
        routes[route] = (routes[route] || 0) + 1;
        const inputs = numbers(row.inputs);
        let msg;
        try {
          const got = callRow(row.variant, fn, inputs);
          if (row.error) msg = checkError(row, got);
          else if (!got.ok) msg = "unexpected error " + got.kind + " on " + got.input;
          else if (["O", "L", "X", "M"].includes(route)) {
            const short = row.id.replace(/^thermo\.psychro\./, "");
            const tol = short in config.exceptions ? config.exceptions[short] : tolOf(spec, route);
            msg = checkValues(spec, row.variant, numbers(row.expected), got, tol);
          } else if (route === "T") msg = checkTable(row, got);
          else if (route === "I") msg = checkRoundTrip(spec, row.variant, row, inputs);
          else if (route === "U") msg = checkUnits(spec, row, inputs);
          else msg = "unknown route " + route;
        } catch (e) {
          msg = String(e.message || e);
        }
        if (msg) failures.push(row.id + " [" + route + "] " + msg);
      }
    }
  }
  console.log("wasm replay: " + files + " files, " + rows + " rows, " + (rows - failures.length) + " passed");
  console.log("rows by route: " + JSON.stringify(routes));
  if (files !== EXPECTED_FILES || rows !== EXPECTED_ROWS) {
    console.error("expected " + EXPECTED_FILES + " files and " + EXPECTED_ROWS + " rows");
    process.exit(1);
  }
  if (failures.length) {
    console.error(failures.length + " rows failed:\n" + failures.slice(0, 50).join("\n"));
    process.exit(1);
  }
}

fromBytes(fs.readFileSync(wasmPath)).then(main, (e) => {
  console.error("cannot load " + wasmPath + ": " + e.message);
  process.exit(1);
});
