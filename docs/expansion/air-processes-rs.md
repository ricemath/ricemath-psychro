# Air-conditioning processes in Rust (`ricemath_psychro::process`)

Added by task PSYCHRO-AIR-PROCESSES-RS. Later tasks for other languages read the signatures below.
SI forms are at `process::`; IP forms (degF, psi, lb/s, Btu/lb) are at `process::ip::`.

## Signatures (SI, `f64`, `Result<_, Error>`)

```text
mix_streams(m1, t1, w1, m2, t2, w2, pressure) -> MixResult
    MixResult { dry_air_flow, t_dry_bulb, hum_ratio, enthalpy, rel_hum, fog: bool }
mix_fraction_for_temperature(t1, w1, t2, w2, t_target, pressure) -> f64
mix_fraction_for_humidity(w1, w2, w_target) -> f64
sensible_heat(m, t_in, t_out, w, pressure) -> f64
coil_loads(m, t_in, w_in, t_out, w_out, t_condensate) -> CoilLoads
    CoilLoads { condensate_flow, total, sensible, latent, sensible_heat_ratio }
humidify_steam(m, t_in, w_in, steam_flow, steam_enthalpy, pressure) -> ProcessState
humidify_adiabatic(t_in, w_in, effectiveness, pressure) -> ProcessState
    ProcessState { t_dry_bulb, hum_ratio, enthalpy, rel_hum }
coil_bypass(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure) -> ProcessState
bypass_factor_of(h_in, h_out, h_adp) -> f64
dry_air_mass_flow(volume_flow, t, w, pressure) -> f64
mix_streams_u(m1, t1, w1, m2, t2, w2: Measured<f64>, pressure) -> Result<MixResultU, UncertainError>
coil_loads_u(m, t_in, w_in, t_out, w_out, t_condensate: Measured<f64>) -> Result<CoilLoadsU, UncertainError>
```

Every balance is per mass flow of dry air. Errors: a flow of 0 or below, a humidity ratio below 0, an
effectiveness or bypass factor outside [0, 1], a target outside the two streams, `w_out > w_in`, a pressure of 0
or below, a non-finite number, and any state that the property functions refuse.

## Sources

- The balances (dry air, water, energy at constant pressure) are derived for this task from the task text.
  Citation: source = task text PSYCHRO-AIR-PROCESSES-RS, locator = the equations of the work list, `read: via`
  (the task is the way); the status is "derived", not "read".
- No handbook was read. The properties (enthalpy, saturation, wet bulb, volume, inverse
  t(h, w)) come from `si.rs` and `ip.rs`, which cite their sources as cited by PsychroLib.
  See also: PROVENANCE.md.
- `h_liquid(t) = c_w t`, `c_w = 4186 J/(kg K)` (1 Btu/(lb degF) in IP, liquid at 32 degF is 0): round value,
  not from a read source. The split of a coil load into sensible and latent parts is a convention
  (sensible part = cooling at the outlet humidity ratio).
- The crate has a `spec/` folder, but it holds one spec for each of the 45 property functions and the spec
  checker counts them; the process functions have no spec file. Their citations are in this note and in
  `src/process.rs`.

## Draft specs in `docs/sverif/`

`expansion.md` row A2 proposes `mix_adiabatic(a: AirInput, b: AirInput, dry_mass_fraction)`. It names the same job
as `mix_streams`, but the arguments differ in meaning (state structs and a fraction instead of two flows, and
the draft rejects condensation, `mix_streams` flags `fog`). So the function of this task was built and the draft
stays where it is. The three YAML drafts in `docs/sverif/proposed/` name no process function; they stay.

## Measured accuracy

The reference values come from `tools/oracle/gen_process.py` (68 cases: winter and summer mixing, fog, deep
cooling with condensate, steam at 100 and 150 degC vapour enthalpies, effectiveness 0, 0.5 and 1, bypass
factors 0 to 1). Tests in `tests/process.rs` agree within 1e-9 relative; conservation of dry air, water and
energy in mixing holds to 1e-12 relative. The `_u` forms use central differences (step 1e-6 of the input),
not exact derivatives.

## Left out, with the reason

- `_f32` forms (`si32`/`ip32` style): the results are structures of many fields and the task limits the
  scope; a later task can round each field once.
- `_propagate` forms with correlation matrices, and `_u` forms for the other functions: the crate's
  `_propagate` machinery holds at most 3 inputs; these functions have 6 or more. The simple functions
  (`sensible_heat`, fractions, `bypass_factor_of`) are linear combinations; a later task adds them.
- `_u` forms in IP units.
- `capi/` and the language folders: the next tasks do that.

## Languages that have these functions now (task PSYCHRO-COMFORT-AND-PROCESSES-C-BINDINGS)

C only (`capi/generated/ricemath_psychro_comfort.h`, SI and IP, `f64`; no `_u` forms). Other languages do not have them yet.

C usage (header `capi/generated/ricemath_psychro_comfort.h`, test `tests/c/capi_comfort.c`): each call returns a status code, writes nothing on error, and gives code 5 for a NULL output. Names end in `_si` or `_ip` for processes, `_f32` for single-precision comfort forms. Results with several values are structs owned by the caller (`rm_psychro_mix_result`, `rm_psychro_process_state`, `rm_psychro_coil_loads`). Example: `rm_psychro_heat_index_f(90.0, 0.85, &hi)` gives 117.47 degF.

## Languages (task PSYCHRO-COMFORT-AND-PROCESSES-NATIVE-PORTS)

Go (`go/process.go`) and Ada (`ada/src/ricemath_psychro-process.ads`, IP) have the process functions now. The wasm module and the Excel add-in do not (reason on `docs/wasm.md` and `docs/excel.md`).
