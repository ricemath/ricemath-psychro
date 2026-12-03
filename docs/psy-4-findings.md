# PSY-4 findings

Cases where a spec text was not good enough for a page. Page text is maintained in the spec sources and generator; fixtures are unchanged. All seven findings are fixed 2026-12.

| Id | Where | What | What the page does |
|---|---|---|---|
| G1 | 15 specs without `formula_tex`: `calc_from_rel_hum`, `calc_from_t_dew_point`, `calc_from_t_wet_bulb`, `hum_ratio_from_rel_hum`, `hum_ratio_from_t_dew_point`, `rel_hum_from_hum_ratio`, `sat_air_enthalpy`, `t_dew_point_from_hum_ratio`, `t_dew_point_from_rel_hum`, `t_dew_point_from_t_wet_bulb`, `t_dew_point_from_vap_pres`, `t_wet_bulb_from_hum_ratio`, `t_wet_bulb_from_rel_hum`, `t_wet_bulb_from_t_dew_point`, `rel_hum_from_t_wet_bulb` | The spec format asks for a formula only for `exact` and `closed`; the solver, composite and bundle functions have none, so their pages show no formula. | fixed 2026-12: Every spec now has a formula, including explicit composition and bundle equations; pages render the spec formula. |
| G2 | all specs, `accuracy.numerical.basis` | Says "not yet measured against an implementation (row PSY-2)". True when written, stale now. | fixed 2026-12: The numerical basis now points to validation-report.json for measurements. |
| G3 | all specs, `validation[].tolerance` | The unit of a tolerance (relative with a floor, or K for a solver output) is not in the field; only the X route says it in `measured_unit`. | fixed 2026-12: Each validation route states tolerance_unit; the page displays it alongside the tolerance. Floors and inverse-route interpretation are documented in docs/spec-format.md. |
| G4 | all specs, `edge_cases` | Codes S01 to S14 are listed with no description text in the specs. | fixed 2026-12: The generator reads the S01-S14 description table in docs/spec-format.md and renders each description beside its covered or excluded code, retaining each exclusion reason. |
| G5 | 37 specs with `accuracy.model.statement: not stated` | Only functions with table or CoolProp rows have a model statement. | fixed 2026-12: Unmeasured model statements have an explanatory note; pages retain measured table/CoolProp comparisons where available and do not invent model accuracy. |
| G6 | `docs/psy-2-spec-findings.md` F1 | F1 says "all" and has no exception row, so it applies to every function by its own text. | fixed 2026-12: F1 now names the functions using saturation-pressure equations, so unrelated function pages no longer list it. |
| G7 | report, temperatures | The relative error of a temperature in degC or degF depends on the zero of the scale. | fixed 2026-12: Pages retain absolute errors and output units beside relative errors and explain the dependence of relative temperature error on the scale zero. |

Decisions of the row (made without the owner, by the plan):

1. Generator language: Rust (`tools/docsgen`), because the repository already has a YAML and a JSON reader in Rust and the gate needs no Python package. No new dependency.
2. The pages in `site/` are committed (the stale check compares them), except `site/assets/psychro-wasm.js` (the wasm module as base64), which `tools/build-site.sh` makes and git ignores.
3. The wasm module is loaded from a base64 script, not by `fetch`, because browsers refuse `fetch` of a local file.
4. The validation report is made by `examples/validation_report.rs`, which reuses `tests/common` (the replay of the Rust tests). The gate re-measures and compares everything except commit, dirty flag and date.
5. The Node replay takes its tolerances from `wasm/replay-config.json`, written by the same example from the specs and from `tests/common/findings.rs`.
