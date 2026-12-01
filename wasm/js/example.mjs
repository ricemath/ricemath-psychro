// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <path of the .wasm file>
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

const psy = await load(readFileSync(process.argv[2]));
const si = { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 };
console.log("inputs of calc_from_rel_hum:", psy.functions.calc_from_rel_hum.inputs.join(", "));

const a = psy.call("calc_from_rel_hum", "si", si);
console.log("f64 si hum_ratio:", String(a.hum_ratio));
console.log("f64 si t_wet_bulb:", String(a.t_wet_bulb));
console.log("f64 si t_dew_point:", String(a.t_dew_point));

const b = psy.call32("calc_from_rel_hum", "si", si);
console.log("f32 si hum_ratio:", String(b.hum_ratio));

const ip = { t_dry_bulb: 77, rel_hum: 0.5, pressure: 14.696 };
const c = psy.call("t_wet_bulb_from_rel_hum", "ip", ip);
console.log("f64 ip t_wet_bulb:", String(c.t_wet_bulb));

try {
  psy.call("calc_from_rel_hum", "si", { ...si, rel_hum: 1.5 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log("error:", e.code, e.kind, e.input);
}
