import { readFileSync } from "node:fs";
import { load, PsychroError } from "../../wasm/js/psychro.js";
import { call, setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

// Each row is the text of a formula and the function the add-in runs for it.
const rows: readonly [string, () => number][] = [
  ["=PSYCHRO.SAT_VAP_PRES(77)", () => fns.sat_vap_pres(77)],
  ["=PSYCHRO.SI_SAT_VAP_PRES(25)", () => fns.si_sat_vap_pres(25)],
  [
    "=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325)",
    () => fns.si_hum_ratio_from_rel_hum(25, 0.5, 101325),
  ],
  [
    "=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(25, 0.5, 101325)",
    () => fns.si_t_dew_point_from_rel_hum(25, 0.5, 101325),
  ],
  [
    "=PSYCHRO.T_WET_BULB_FROM_REL_HUM(77, 0.5, 14.696)",
    () => fns.t_wet_bulb_from_rel_hum(77, 0.5, 14.696),
  ],
  // A relative humidity above 1 is out of range.
  [
    "=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 1.5, 101325)",
    () => fns.si_hum_ratio_from_rel_hum(25, 1.5, 101325),
  ],
  // A name that the module does not know. No cell can reach this by typing; the mapping is the same.
  [
    "=PSYCHRO.NO_SUCH_FUNCTION(1)",
    (): number =>
      call((): number => {
        throw new PsychroError(100, "unknown_function", "", "no_such_function", "si");
      }),
  ],
];

for (const [formula, run] of rows) {
  try {
    console.log(`${formula} -> ${Number(run().toPrecision(12))}`);
  } catch (error) {
    const { code } = error as { code: string };
    console.log(`${formula} -> ${code} ${(error as Error).message}`);
  }
}
