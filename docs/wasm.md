# WebAssembly module and JavaScript module

The WebAssembly module is a thin layer over the core crate. It has no formula of its own, and it is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | `wasm/js/psychro.js` with `.d.ts` | done |
| 2 | gate step: smoke test and types check under Node | done |
| 3 | fixture replay with the bits of the native build | done |
| 4 | document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/psychro
```

Use Node 22 or later.
The npm page is https://www.npmjs.com/package/@ricemath/psychro.

## Build from source

The target is an owner or toolchain step. The gate does not install it:

```sh
rustup target add wasm32-unknown-unknown
```

Build the module:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-psychro-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm`. There is no wasm-bindgen, no wasm-pack and no npm in this build.

## Use from Node

```js
import { load } from "./psychro.js";
import { readFileSync } from "node:fs";

const psy = await load(readFileSync("ricemath_psychro_wasm.wasm"));
```

In a browser, give `load` a compiled module:

```js
import { load } from "./psychro.js";

const module = await WebAssembly.compileStreaming(fetch("ricemath_psychro_wasm.wasm"));
const psy = await load(module);
```

## Module ABI

The module exports a plain C ABI. It imports nothing. Variant `0` is SI and variant `1` is IP. Pointer results are byte offsets into the exported linear memory `memory`. A length export is the matching byte length. The input buffer holds 8 values and the output buffer holds 8 values.

| Name | Arguments | Result |
|---|---|---|
| `psy_function_count` | | `u32` |
| `psy_function_name` | `i: u32` | `u32` |
| `psy_function_name_len` | `i: u32` | `u32` |
| `psy_input_count` | `i: u32` | `u32` |
| `psy_input_name` | `i: u32`, `k: u32` | `u32` |
| `psy_input_name_len` | `i: u32`, `k: u32` | `u32` |
| `psy_output_count` | `i: u32` | `u32` |
| `psy_output_name` | `i: u32`, `k: u32` | `u32` |
| `psy_output_name_len` | `i: u32`, `k: u32` | `u32` |
| `psy_has_variant` | `i: u32`, `variant: u32` | `u32` |
| `psy_args_ptr` | | `u32` |
| `psy_out_ptr` | | `u32` |
| `psy_call` | `i: u32`, `variant: u32` | `i32` |
| `psy_error_kind` | | `u32` |
| `psy_error_kind_len` | | `u32` |
| `psy_error_input` | | `u32` |
| `psy_error_input_len` | | `u32` |
| `psy_args_ptr_f32` | | `u32` |
| `psy_out_ptr_f32` | | `u32` |
| `psy_call_f32` | `i: u32`, `variant: u32` | `i32` |
| `<name>_f32` | `variant: u32` | `i32` |

There is one `<name>_f32` export for each of the 45 function names, in the index order of `wasm/src/table.rs`. Each one calls `psy_call_f32` with that index.

| Code | Kind |
|---|---|
| 0 | success |
| 1 | `out_of_range` |
| 2 | `inconsistent_inputs` |
| 3 | `no_convergence` |
| 4 | `non_finite` |
| 100 | `unknown_function` |
| 101 | `unknown_variant` |

`psy_call` and `psy_call_f32` return these codes. Codes 1 to 4 leave the kind and the input name in `psy_error_kind` and `psy_error_input`. Codes 100 and 101 do not.

## JavaScript module

`wasm/js/psychro.js` is an ES module. It exports `CODE`, `PsychroError`, and `load`. `CODE` is the frozen map of the codes above. `load(source)` takes an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`, instantiates it with the import object `{}`, and returns a frozen object:

| Member | Role |
|---|---|
| `exports` | `instance.exports` |
| `names` | frozen array of the 45 names, in index order |
| `functions` | frozen object of name to frozen `{ index, name, inputs, outputs, variants }` |
| `has(name, variant)` | whether that function lists the variant |
| `call(name, variant, inputs)` | f64 call through `psy_call` |
| `call32(name, variant, inputs)` | f32 call through the named `<name>_f32` export |

`variants` holds `"si"`, `"ip"`, or both. `call` and `call32` take `variant` `"si"` (0) or `"ip"` (1) and an `inputs` object keyed by input name. They write the inputs in `functions[name].inputs` order. `call32` writes a `Float32Array`, so each input is rounded the way `Math.fround` rounds. On code 0 they return a frozen object of output name to number. On any other code they throw `PsychroError`. They throw `TypeError`, and call no export, when the name is unknown, the variant text is not `"si"` or `"ip"`, an input is missing, an input name is not one of that function, or a value is not a number.

`PsychroError` has `name` `"PsychroError"`, `code`, `kind`, `input`, `fn`, and `variant`. For codes 1 to 4, `kind` and `input` are the module text. For code 100, `kind` is `unknown_function` and `input` is `""`. For code 101, `kind` is `unknown_variant` and `input` is `""`. The message is `` `${fn} (${variant}): ${kind}` ``, plus `` ` on input ${input}` `` when `input` is not empty.

```js
import { load } from "./psychro.js";
import { readFileSync } from "node:fs";

const psychro = await load(readFileSync("ricemath_psychro_wasm.wasm"));
const air = psychro.call("calc_from_rel_hum", "si", {
  t_dry_bulb: 25,
  rel_hum: 0.5,
  pressure: 101325,
});
```

In the repository, the `.wasm` file is not in this folder: the caller gives its bytes to `load`. The npm package `@ricemath/psychro` (`npm install @ricemath/psychro`) ships the module as `psychro.wasm` next to `psychro.js`, and `load()` with no argument loads it (Node reads the file; a browser fetches it). `wasm/build-npm.sh` builds the module and copies it and the licence files into `wasm/js/`; these copies are git-ignored. The calculator pages keep the classic script `tools/docsgen/assets/psychro.js`, so that they work from a local folder.

## Rules

- One instance is for one thread and one call at a time.
- `call` copies the outputs out of the module memory.
- f32 inputs are rounded as `Math.fround` rounds them. The result is computed in f64 and rounded once (README, `## Embedded use`).
- `@ricemath/psychro` is published only by `.github/workflows/npm.yml` (tags `npm-v*`, npm trusted publishing, no token secret). The owner does the first publish.
- The calculator pages keep the classic script `tools/docsgen/assets/psychro.js`.

## Example

The file is `wasm/js/example.mjs`. Run it with:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs; tools/gate.sh compares it -->
```text
inputs of calc_from_rel_hum: t_dry_bulb, rel_hum, pressure
f64 si hum_ratio: 0.009881043690749587
f64 si t_wet_bulb: 17.889342251605253
f64 si t_dew_point: 13.86397326950961
f32 si hum_ratio: 0.009881043806672096
f64 ip t_wet_bulb: 64.19605503134997
error: 1 out_of_range rel_hum
```

## Tests

`tools/gate.sh` runs this step after `wasm module builds and replays every fixture row under Node` and before `native C API generated sources are current`:

```
step "wasm: JavaScript module wasm/js/psychro.js, smoke test and types check under Node"
```

When `node` is missing the step prints `SKIPPED: node is not installed; JavaScript module checks`. When the target `wasm32-unknown-unknown` is missing it prints `SKIPPED: the rust target wasm32-unknown-unknown is not installed; JavaScript module checks`. Otherwise it runs the two scripts on the release wasm file from the step before it.

`node tools/wasm-replay/check-types.mjs <wasm>` reads `wasm/js/psychro.js` and `wasm/js/psychro.d.ts`. It checks the value exports against the module namespace, and that each value declaration is one of those exports. It loads the module and checks `FunctionName`, the `Psychro` and `FunctionInfo` members, and `CODE`, then checks that `wasm/js/package.json` is a private ES module named `@ricemath/psychro` with no `dependencies`. The last line is `types check: <n> exports, <m> declarations, <k> names match`.

`node tools/wasm-replay/smoke.mjs <wasm>` checks that the wasm module imports nothing, and that names, inputs, outputs and variants match the calculator loader. For one good oracle row of each function and variant, `call` matches that loader bit for bit and `call32` matches the named `<name>_f32` export. It checks the stated `PsychroError` and `TypeError` cases, frozen results, and 10000 stable calls. The last line is `js smoke: <n> checks passed`.

## Proof of equal bits

The catalog rule is bit-identical results (pinned `libm`, software floats). The wasm build must give the same bits as the native build on every fixture input, in f64 and f32.

`cargo run -p ricemath-psychro-wasm --example fixture_bits` prints the native result of every fixture input as bits (`F64` and `F32` lines, then `END <count>`). Route U rows add a second call in IP units. `node tools/wasm-replay/bits.mjs <wasm>` reads those lines and replays each call through `load` of `wasm/js/psychro.js` (`call`, `call32`). It also replays each F64 call through the loader of the calculators. It compares the code, the kind and input of an error, the count of outputs and the bits of each output.

NaN rule: two NaN values count as equal, because WebAssembly does not fix the sign of a NaN. Every other value compares all 64 or 32 bits, so `-0` and `0` differ.

The script exits 1 on a difference, on a missing or wrong `END` line, or when the count of F64 lines is below `totals.rows` of `tests/fixtures/measurements.json`. On success it prints one line `wasm bits: <n> f64 calls and <m> f32 calls equal the native build; <k> calls through the calculator loader`. The run of this row printed `wasm bits: 10758 f64 calls and 10758 f32 calls equal the native build; 10758 calls through the calculator loader`.

## Comfort indices

The module exports a table of its own for the comfort indices, so the 45 functions keep their indices. Call `psy_comfort_count()` and `psy_comfort_name(i)` to list them, write the inputs at `psy_args_ptr()` (f64) or `psy_args_ptr_f32()`, call `psy_comfort_call(i)` or `psy_comfort_call_f32(i)`, and read the result at `psy_out_ptr()` or `psy_out_ptr_f32()`. A return value of 0 is success; the error code and text are as for `psy_call`.

The 12 functions are `heat_index_f`, `heat_index_c`, `heat_index_f_or_air`, `heat_index_c_or_air`, `heat_index_in_fitted_range` (1 or 0), `wind_chill_f`, `wind_chill_c`, `wind_chill_f_or_air`, `wind_chill_c_or_air`, `humidex`, `humidex_from_rh` and `humidex_band` (0 to 4). All 12 have a 32-bit form. The module has no allocation. Example: `heat_index_f(90, 0.85)` gives 117.47 degF.

The 8 `_u` forms are in the wasm module (table `psy_cu_*`) and in the loader as `psy.uncertain.<name>(...)`. Each input is a number or `{ value, stdDev }`; `fit_uncertainty` and `pressure` are plain numbers. A function with one output gives `{ value, stdDev }`; `mix_streams_u` and `coil_loads_u` give an object with one such record for each output. A bad input throws a `PsychroError`. `wasm/tests/comfort_uncertain.mjs` replays them. The loader `wasm/js/psychro.js` gives both tables as `engine.comfort.<name>(...)` and `engine.process.si.<name>(...)` or `engine.process.ip.<name>(...)` (positional f64 inputs; a process with several outputs gives an array). `node tools/wasm-replay/comfort.mjs <wasm>` replays `tests/fixtures/comfort/comfort.tsv` and tests invalid inputs.

## Air processes

The module has a second table of its own for the air processes. It has 20 functions: 10 processes, each in SI units (suffix `_si`: degC, kg/s, J/kg, Pa) and in IP units (suffix `_ip`: degF, lb/s, Btu/lb, psi). The names are the C names without the prefix `rm_psychro_`: `mix_streams`, `mix_fraction_for_temperature`, `mix_fraction_for_humidity`, `sensible_heat`, `coil_loads`, `humidify_steam`, `humidify_adiabatic`, `coil_bypass`, `bypass_factor_of` and `dry_air_mass_flow`. Call `psy_process_count()`, `psy_process_name(i)`, `psy_process_input_name(i, k)` and `psy_process_output_name(i, k)` to list them. Write the inputs at `psy_args_ptr()` in the order of the C signature, call `psy_process_call(i)`, and read the results at `psy_out_ptr()`. The output names tell the order: for example `mix_streams_si` gives `dry_air_flow`, `t_dry_bulb`, `hum_ratio`, `enthalpy`, `rel_hum` and `fog` (1 or 0). A return value of 0 is success; the error code and text are as for `psy_call`. These functions have no 32-bit form, as in the C library.

`node tools/wasm-replay/process.mjs <wasm>` replays `tests/fixtures/process/si_process.jsonl`, gives each function a NaN input, and fails with the names of the C header functions that the module does not have.

## Bulk values and statistics

The six binary64 bulk functions work in SI and IP through `psy.bulk(name, unit, inputs, options)`.
Options select summary, limits, histogram, groups, first row and optional output storage.
`psy.statistics(options)` creates reusable native state with `result()`, `merge(other)` and
`close()`. Counts and calculations come from the Rust batch library. Failed rows retain C
status codes; rejected options throw `PsychroError` with code 11. Existing scalar calls are
unchanged. See the [bulk guide](guide/bulk-data.md#javascript-wasm) for an example and limits.
The gate runs `node --test wasm/tests/bulk_statistics.mjs` against the native Rust reference.
