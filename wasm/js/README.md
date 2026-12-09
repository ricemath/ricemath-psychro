# @ricemath/psychro

This package calculates psychrometric values of moist air, such as humidity ratio, wet-bulb temperature, dew point, enthalpy and density.
Every number comes from the packaged `.wasm` file.
The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/psychro
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/psychro";

const psy = await load();
const air = psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(air.hum_ratio); // 0.009881043690749587
console.log(air.t_wet_bulb); // 17.889342251605253
console.log(air.t_dew_point); // 13.86397326950961
```

## Example (browser)

Call `load()` with no argument.
It fetches `psychro.wasm` from the folder of `psychro.js`.

A bundler can move the `.wasm` file.
Then fetch the file yourself and pass the bytes or a `WebAssembly.Module`:

```js
import { load } from "@ricemath/psychro";

const url = "/assets/psychro.wasm"; // the new place of the file
const psy = await load(await (await fetch(url)).arrayBuffer());
// or: await load(await WebAssembly.compileStreaming(fetch(url)));
```

## Functions

| Export | Role |
|---|---|
| `load(source?)` | Returns a promise of a `Psychro` object. With no argument it loads the packaged `psychro.wasm`. |
| `psy.call(name, variant, inputs)` | Calculates in f64. Returns a frozen object of output name to number. |
| `psy.call32(name, variant, inputs)` | Calculates with f32 inputs and rounds the result once to f32. |
| `psy.has(name, variant)` | Tells if the function has the variant. |
| `psy.names` | The 45 function names. |
| `psy.functions` | For each name: `index`, `name`, `inputs`, `outputs` and `variants`. |
| `psy.exports` | The raw exports of the WebAssembly instance. |
| `CODE` | The frozen map of error codes. |
| `PsychroError` | The error class. |

The variant is `"si"` or `"ip"`.
The inputs are an object keyed by input name.
Use `psy.functions[name].inputs` to see the input names of a function.
The types in `psychro.d.ts` list all 45 function names, for example `calc_from_rel_hum`, `sat_vap_pres`, `moist_air_enthalpy` and `t_dew_point_from_rel_hum`.

## Errors

A failed calculation throws `PsychroError`.
It has `code`, `kind`, `input`, `fn` and `variant`.

| Code | Kind |
|---|---|
| 1 | `out_of_range` |
| 2 | `inconsistent_inputs` |
| 3 | `no_convergence` |
| 4 | `non_finite` |
| 100 | `unknown_function` |
| 101 | `unknown_variant` |

For codes 1 to 4, `input` names the input that caused the error.
For codes 100 and 101, `input` is an empty string.
An unknown name or variant, a missing input or a value that is not a number throws `TypeError`.

## Numbers and accuracy

All values are JavaScript numbers.
`call` computes in f64.
`call32` rounds each input as `Math.fround` rounds it, computes in f64 and rounds the result once.
The WebAssembly build gives the same bits as the native Rust build on every fixture input, in f64 and in f32.
One instance is for one thread and one call at a time.

## Documentation

https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option.
See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
