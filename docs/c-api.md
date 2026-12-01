# The C API of ricemath-psychro

The C library `ricemath-psychro-capi` (folder `capi/`) is a thin layer over the Rust crate
`ricemath-psychro`. Each C function checks its output pointers, calls the Rust function of the
same name and writes the result. It adds no formula of its own. The same fixtures prove it: the
gate replays every f64 and f32 fixture row through the C functions in a C99 program
(`capi/tests/replay.c`), at the tolerances of the specs. The library is not published.

The table of all functions, with their inputs, outputs and units, is
[docs/generated/c-functions.md](generated/c-functions.md).

## Build

```sh
cargo build --release -p ricemath-psychro-capi
```

This writes the static library `target/release/libricemath_psychro_capi.a` and the shared
library `target/release/libricemath_psychro_capi.so`. The header is
`capi/generated/ricemath_psychro.h`. `tools/gen_capi.py` generates it from the specs; do not edit
it. The header is valid C99 and C++11 (it has `extern "C"`).

## Compile and link on Linux

With the static library (the Rust standard library needs `-ldl -lpthread -lm`):

```sh
cc -std=c99 -I capi/generated prog.c target/release/libricemath_psychro_capi.a \
  -ldl -lpthread -lm -o prog
./prog
```

With the shared library:

```sh
cc -std=c99 -I capi/generated prog.c -L target/release -lricemath_psychro_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Microcontrollers (no_std static library)

Install the target as an owner or toolchain setup step; the offline gate does not install it:

```sh
rustup target add thumbv7em-none-eabihf
```

Build only the static library, without the default `std` feature:

```sh
cargo rustc --offline --release -p ricemath-psychro-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a`.
Use the same header, `capi/generated/ricemath_psychro.h`. The C code must use the target's
hard-float ABI, for example `-mthumb -mcpu=cortex-m4 -mfloat-abi=hard -mfpu=fpv4-sp-d16`.
Link without `-ldl -lpthread -lm`. The library allocates nothing and has no global state.
The f32 functions compute internally in f64; on controllers with only single-precision
hardware, those operations run in software (README.md, "Embedded use").

The core functions return errors and do not panic. For bare-metal builds without `std`,
the static library supplies a panic handler that spins forever: it is the last Rust artifact
of a firmware image and must hold the handler. A firmware links one Rust static library only.

The gate compiles the header freestanding and checks that the header names equal the
exported symbols of both the host library and this Cortex-M static library. The machine
field of the Cortex-M library is `arm`.

## Names

Each function of the Rust crate has up to four C functions:
`rm_psychro_<name>_<units>` (f64) and `rm_psychro_<name>_<units>_f32` (f32), where `<name>` is the
Rust name and `<units>` is `si` or `ip`. Example: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`.
The inputs come first, in the order of the Rust function. Then follows one output pointer for each
output, named `out_<output>`, in spec order. A bundle (`calc_from_*`) has seven output pointers.
Each function returns an `int32_t` code.

## Error codes and the helper functions

| Code | Meaning |
|---|---|
| 0 | success; every output is written |
| kind | an error that names no input |
| kind + 256 * (k + 1) | an error that names input k (0 for the first input) |
| 5 | an output pointer is `NULL` (kind `null_pointer`) |

Kinds: 1 `out_of_range`, 2 `inconsistent_inputs`, 3 `no_convergence`, 4 `non_finite`. On any error
no output is written.

- `int32_t rm_psychro_error_kind(int32_t code)` returns the kind (the low byte of the code).
- `const char *rm_psychro_error_kind_name(int32_t code)` returns the name of the kind (`ok` for 0,
  `unknown` for an unknown kind).

`rm_psychro_version()` returns the version of the Rust crate. All three return values need no
free: the strings are static.

## Threads

The library has no global state and no lock. Any number of threads can call any function at the
same time. Only one rule applies: two calls that run at the same time must not write to the same
output object. The gate runs `capi/tests/threads.c`: 4 threads call 3 functions (a closed
function, a composite function with an iteration and a bundle) 100000 times each, and every
result is bit-equal to the result of one thread.

## Units

The `_si` functions use degC (K for the Kelvin conversions), Pa, kg/kg, J/kg (per mass of dry
air), m3/kg, kg/m3 and m. The `_ip` functions use degF (degR for the Rankine conversions), psi,
lb/lb, Btu/lb, ft3/lb, lb/ft3 and ft. Relative humidity and degree of saturation are ratios
(0 to 1). The unit of each input and output is in the header and in the function table.

## Precision

The f64 functions take and write `double`. The `_f32` functions take and write `float`: the
inputs widen to f64, the computation is the f64 computation, and each output rounds once to
`float`. A `float` input such as `0.1f` is not the `double` value 0.1.

## Example

The complete program is `capi/examples/example.c`. The gate compiles it with
`cc -std=c99 -Wall -Wextra -Werror -pedantic`, links it with the static and with the shared
library, runs it, and compares its output with the block below. If the two differ, the gate fails.

<!-- expected output of capi/examples/example.c; tools/gate.sh compares it -->
```text
humidity ratio 0.009881 kg/kg, wet bulb 17.889 degC, dew point 13.864 degC
enthalpy 50322.0 J/kg, volume 0.8580 m3/kg
f32 humidity ratio 0.009881 kg/kg
IP wet bulb 64.196 degF
rel_hum 1.5: code 513, kind out_of_range, input 1
```

The last line shows an error: `rel_hum` (input 1) is outside 0 to 1, so the code is
1 + 256 * 2 = 513 and the output is not written.
