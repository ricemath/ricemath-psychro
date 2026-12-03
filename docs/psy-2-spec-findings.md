# PSY-2 spec findings

Historical findings where a spec or fixture could not be met as written, and decisions the specs left open. F2 to F5 and F9 are fixed 2026-12: the generated specs now state the measured test bounds and the liquid-water limit qualification. Fixtures and implementation are unchanged. The specs use the largest measured per-row bound for each affected route; `tests/common/findings.rs` no longer holds exceptions.

| Id | Function, rows | Field | Spec says | Measured | Proposed |
|---|---|---|---|---|---|
<<<<<<< HEAD
| F1 | `calc_from_rel_hum`, `calc_from_t_dew_point`, `calc_from_t_wet_bulb`, `degree_of_saturation`, `hum_ratio_from_rel_hum`, `hum_ratio_from_t_dew_point`, `hum_ratio_from_t_wet_bulb`, `rel_hum_from_hum_ratio`, `rel_hum_from_t_dew_point`, `rel_hum_from_t_wet_bulb`, `rel_hum_from_vap_pres`, `sat_air_enthalpy`, `sat_hum_ratio`, `sat_vap_pres`, `t_dew_point_from_hum_ratio`, `t_dew_point_from_rel_hum`, `t_dew_point_from_t_wet_bulb`, `t_dew_point_from_vap_pres`, `t_wet_bulb_from_hum_ratio`, `t_wet_bulb_from_rel_hum`, `t_wet_bulb_from_t_dew_point`, `vap_pres_from_rel_hum`, `vap_pres_from_t_dew_point`, `vapor_pressure_deficit`, S04 rows | triple-point branch | oracle: binary64 0.01 (32.018) is above the triple point, liquid branch | PsychroLib `<=` fails 36 rows | keep `t < t_triple` for ice (done, no test exception) |
| F2 | `t_celsius_from_t_kelvin` si O 0001-0005; `t_fahrenheit_from_t_rankine` ip O 0001-0003 | route O tolerance 2.3e-16 (relative, floor 1) | the oracle subtracts the exact decimal 273.15 (459.67) | up to 2.84e-14 abs (spec numerical abs bound 1e-9, 2e-9: met) | O tolerance 3e-14 absolute for these two functions |
| F3 | `hum_ratio_from_t_wet_bulb` O 0030 (si, ip) | O tolerance 1e-12 | the wet-bulb equation amplifies the rounding of exp(ln pws) about 400 times | si 2.4e-12, ip 1.3e-12 (relative, floor 1e-7) | O tolerance 3e-12 for this row, or 1e-11 for the function |
| F4 | `t_dew_point_from_t_wet_bulb` O 0030, 0084 (si, ip) | O tolerance 1e-11 K | tiny humidity ratio, ill-conditioned | si 2.06e-11 and 1.04e-9 K; ip 1.15e-11 and 8.8e-11 K | 2e-9 K (spec numerical abs: 1e-9 SI, 2e-9 IP; 0084 si is 1.04e-9, just above) |
| F5 | `vapor_pressure_deficit` si L 0069-0071 | L tolerance 1e-9 (relative, floor 1e-9) | state saturated within rounding, so the deficit is zero | about 2e-6 (absolute value about 2e-15 vs the oracle 1e-17) | cancellation in `pws - pw`; give L an absolute tolerance of 1e-14 Pa |
=======
| F1 | all, S04 rows | triple-point branch | oracle: binary64 0.01 (32.018) is above the triple point, liquid branch | PsychroLib `<=` fails 36 rows | keep `t < t_triple` for ice (done, no test exception) |
| F2 | `t_celsius_from_t_kelvin` si O 0001-0005; `t_fahrenheit_from_t_rankine` ip O 0001-0003 | route O tolerance 2.3e-16 (relative, floor 1) | the oracle subtracts the exact decimal 273.15 (459.67) | up to 2.84e-14 abs (spec numerical abs bound 1e-9, 2e-9: met) | fixed 2026-12: route O 2.3e-14 for Celsius, 1.7e-14 for Fahrenheit (relative, floor 1); exact-decimal oracle offsets differ from binary64 |
| F3 | `hum_ratio_from_t_wet_bulb` O 0030 (si, ip) | O tolerance 1e-12 | the wet-bulb equation amplifies the rounding of exp(ln pws) about 400 times | si 2.4e-12, ip 1.3e-12 (relative, floor 1e-7) | fixed 2026-12: route O 2.5e-12 (relative, floor 1e-7); saturation-pressure rounding is amplified |
| F4 | `t_dew_point_from_t_wet_bulb` O 0030, 0084 (si, ip) | O tolerance 1e-11 K | tiny humidity ratio, ill-conditioned | si 2.06e-11 and 1.04e-9 K; ip 1.15e-11 and 8.8e-11 K | fixed 2026-12: route O 1.1e-9 K; numerical SI abs 1.1e-9; tiny humidity ratios make the chain ill-conditioned |
| F5 | `vapor_pressure_deficit` si L 0069-0071 | L tolerance 1e-9 (relative, floor 1e-9) | state saturated within rounding, so the deficit is zero | about 2e-6 (absolute value about 2e-15 vs the oracle 1e-17) | fixed 2026-12: route L 2.5e-6 (relative, floor 1e-9); cancellation near saturation |
>>>>>>> origin/dev-001

Other decisions:

- **F1 detail.** PsychroLib uses `t <= t_triple` for the ice branch. The oracle rows at the S04 points treat the binary64 number nearest 0.01 degC (32.018 degF), which is above the decimal triple point, as liquid. The crate uses `t < t_triple`. The inverse at the gap follows the plan (smallest temperature whose pressure is at least the given one).
- **F6 guards added.** Absolute temperature at or below 0 gives `out_of_range`; an overflowing intermediate gives `out_of_range` for the principal input; pressure at or below 0 gives `out_of_range`. These are not in a spec as separate rows.
- **F7 (S14).** `exp`, `ln` and `powf` come from the platform libm, so bit equality across x86-64 and ARM is only certain for functions that use `+ - * /`. Tests pin repeatability on every function and bit equality for the arithmetic-only ones. Other functions are held to the spec bound.
- **F8 (route P).** No spec lists a property route. `tests/routes.rs` has property tests (ordering of dew point, wet bulb and dry bulb, monotonic saturation pressure over the triple point, bounded outputs) as an addition.
- **F9 (route L below freezing), fixed 2026-12.** At wet bulb equal to dry bulb below freezing, equation 35 does not give the saturation humidity ratio exactly (2e-4 relative at -57 degC). The direct limit test checks liquid-water states only. The fixture L rows are replayed unchanged. The generated hum_ratio_from_t_wet_bulb spec now limits the saturation identity to liquid-water states and explains the below-freezing discrepancy.
- **S12.** The crate has no array API; the rule is that of `Iterator::map`: one result per element, no effect between elements.

## Not measured

- `cargo deny check advisories`: the RustSec database is not in `~/.cargo/advisory-dbs`, and nothing is fetched. `licenses`, `bans` and `sources` were run offline with the `deny.toml` of the repository: all ok.
- Coverage (`cargo llvm-cov`, lines, final run): ip.rs 100 %, si.rs 100 %, system.rs 98.6 %, error.rs 92.6 %, total 98.9 %. Branch coverage is not available on this toolchain.
- Build on ARM, release-profile test run, f32 (S13 excluded by the specs), Miri.
