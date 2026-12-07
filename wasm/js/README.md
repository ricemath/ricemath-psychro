# @ricemath/psychro

Psychrometric functions of the Rust crate ricemath-psychro, compiled to WebAssembly, with a small
ES module wrapper. The wrapper computes nothing: every value comes from the WebAssembly module.

```sh
npm install @ricemath/psychro
```

Node 22 or later:

```js
import { load, PsychroError } from "@ricemath/psychro";

const psy = await load(); // loads psychro.wasm from the package
const out = psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 0.5, pressure: 101325 });
console.log(out.hum_ratio, out.t_wet_bulb, out.t_dew_point);
try {
  psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 25, rel_hum: 1.5, pressure: 101325 });
} catch (e) {
  if (e instanceof PsychroError) console.log(e.code, e.kind, e.input);
}
```

`load(bytes)` with the bytes of a .wasm file (or a `WebAssembly.Module`) also works. In a
browser, `load()` fetches `psychro.wasm` next to `psychro.js`.

Functions, units, variants (`"si"`, `"ip"`), the f32 calls (`call32`) and the error codes:
[docs/wasm.md](https://github.com/ricemath/ricemath-psychro-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
