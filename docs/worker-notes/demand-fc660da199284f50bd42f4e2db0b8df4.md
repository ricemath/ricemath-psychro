I will inspect the repository plan, math calls, and fixture validation before editing.
I will centralize transcendental operations through libm and add deterministic output checks.
I will retain existing fixture tolerances and report measured per-function ULP changes.
I will run focused checks and the repository gate, and leave generated STATUS.md uncommitted.

Added the ULP measurement example; next I will capture the std baseline before changing the math backend.

The local cache contains libm 0.2.16 (MIT); cargo-deny is not installed. Added source-boundary, output-hash and BDD acceptance checks; the std baseline is compiling.

Switched all five core calls to pinned libm software paths. Focused checks found and corrected a duplicate replay32 module import and a source-check false positive on the approved math wrappers; recording the measured checksum next.

Commit-message measurements: maximum binary64 ULP distance from the rounded 50-digit oracle, over both unit systems and all outputs per function. The measurement example is examples/ulp_accuracy.rs. These are ordered-bit distances, so near-zero cancellation and opposite signs can produce large distances; no tolerance is changed.

| Function | Before (std) | After (libm) |
|---|---:|---:|
| calc_from_rel_hum | 789 | 789 |
| calc_from_t_dew_point | 679 | 679 |
| calc_from_t_wet_bulb | 18737 | 18737 |
| degree_of_saturation | 832 | 832 |
| dry_air_density | 2 | 2 |
| dry_air_enthalpy | 1 | 1 |
| dry_air_volume | 2 | 2 |
| hum_ratio_from_enthalpy_and_t_dry_bulb | 59 | 59 |
| hum_ratio_from_rel_hum | 1202 | 1202 |
| hum_ratio_from_specific_hum | 0 | 0 |
| hum_ratio_from_t_dew_point | 50 | 50 |
| hum_ratio_from_t_wet_bulb | 18737 | 18737 |
| hum_ratio_from_vap_pres | 2 | 2 |
| moist_air_density | 3 | 3 |
| moist_air_enthalpy | 4 | 4 |
| moist_air_volume | 3 | 3 |
| rel_hum_from_hum_ratio | 37 | 37 |
| rel_hum_from_t_dew_point | 78 | 78 |
| rel_hum_from_t_wet_bulb | 15612 | 15612 |
| rel_hum_from_vap_pres | 64 | 64 |
| sat_air_enthalpy | 510 | 510 |
| sat_hum_ratio | 457 | 457 |
| sat_vap_pres | 64 | 64 |
| sea_level_pressure | 2 | 2 |
| specific_hum_from_hum_ratio | 1 | 1 |
| standard_atm_pressure | 3 | 3 |
| standard_atm_temperature | 1 | 1 |
| station_pressure | 3 | 3 |
| t_celsius_from_t_kelvin | 4402718995717396891 | 4402718995717396891 |
| t_dew_point_from_hum_ratio | 3827115 | 3827115 |
| t_dew_point_from_rel_hum | 3768058 | 3768058 |
| t_dew_point_from_t_wet_bulb | 3639330 | 3639330 |
| t_dew_point_from_vap_pres | 3795726 | 3795726 |
| t_dry_bulb_from_enthalpy_and_hum_ratio | 587 | 587 |
| t_dry_bulb_from_moist_air_volume_and_hum_ratio | 1024 | 1024 |
| t_fahrenheit_from_t_rankine | 4400557267896259052 | 4400557267896259052 |
| t_kelvin_from_t_celsius | 1 | 1 |
| t_rankine_from_t_fahrenheit | 1 | 1 |
| t_wet_bulb_from_hum_ratio | 64 | 64 |
| t_wet_bulb_from_rel_hum | 33 | 33 |
| t_wet_bulb_from_t_dew_point | 43 | 43 |
| vap_pres_from_hum_ratio | 2 | 2 |
| vap_pres_from_rel_hum | 64 | 64 |
| vap_pres_from_t_dew_point | 50 | 57 |
| vapor_pressure_deficit | 8752490281395098323 | 8752490281395098323 |

Measured FNV-1a output checksum: 57de0053dc660d14, all 10,404 fixture rows at both precisions. No cross-architecture workflow exists in this checkout. cargo-deny is unavailable; cached libm Cargo.toml and LICENSE.txt both declare MIT.

Focused Rust checks passed: source guard, committed hash, and every f64/f32 fixture replay at existing tolerances (all under a minute). BDD collection is blocked because pytest-bdd is not installed. The full gate is running.

The full Rust workspace checks, clippy, docs, and spec checker passed. The gate detected changed validation-report measurements; refreshed the report and its derived site pages without changing fixture files or tolerances. Release-mode checksum verification is running.

Release-mode source guard and checksum passed (0.08 s). Refreshed docs/accuracy-measured.md from the existing measurement example; updated the Python lockfile offline with only the new libm dependency. The final gate is progressing through Python binding clippy.

Finished: tools/gate.sh is GREEN, including workspace tests, clippy, documentation, Python binding clippy, all 10,404 wasm fixture rows, f32 wasm/native contract, and release checks. Debug and release determinism checks pass. STATUS.md, specs, fixtures, and oracle generators are unchanged. Remaining environment-only checks: cargo deny --offline check licenses bans sources (cargo-deny missing) and python3 -m pytest -q tests/test_bdd_portable_math.py (pytest-bdd missing). No git writes, push, or publication performed; the launcher must include the per-function ULP table above in its commit message.
