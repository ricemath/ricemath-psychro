# Benchmarks of the batch API

Rerun from the repository root:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

To measure the scalar-only default build, use:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

SIMD timings require `--features simd`; without it, both batch columns use scalar kernels.

Measures the SI functions `moist_air_enthalpy`, `moist_air_volume` and `hum_ratio_from_vap_pres` using a scalar loop (one `si::` call per lane), batch with the scalar kernel, and batch with the SIMD kernel. The other functions outside the six-function batch API are not batched because they call the soft-float `libm` or a solver.

Lane k of n uses t_dry_bulb = -20 + 60 * k / n degC, hum_ratio = 0.001 + 0.02 * k / n, pressure = 101325 Pa, and vap_pres = 100 + 3000 * k / n Pa, with separate multiplies and adds. Inputs and output storage are allocated before timing. Each way checks every lane against the scalar loop bit for bit before timing. Batch kernels run in separate child processes because selection happens once per process.

Reports median nanoseconds per lane over 7 runs; each run repeats the call to process at least 1,000,000 lanes. Speed-up is batch scalar kernel time divided by batch SIMD kernel time.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Batch scalar kernel: scalar; batch SIMD kernel: x86-64-v3 avx2. On targets without SIMD, the latter uses scalar fallback.

| function | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---:|---:|---:|---:|---:|
| moist_air_enthalpy | 1000 | 13.431 | 23.469 | 15.877 | 1.478 |
| moist_air_enthalpy | 100000 | 13.728 | 27.436 | 18.621 | 1.473 |
| moist_air_volume | 1000 | 20.113 | 23.578 | 17.099 | 1.379 |
| moist_air_volume | 100000 | 26.021 | 17.580 | 17.123 | 1.027 |
| hum_ratio_from_vap_pres | 1000 | 15.459 | 25.378 | 19.469 | 1.304 |
| hum_ratio_from_vap_pres | 100000 | 15.507 | 19.696 | 20.735 | 0.950 |

The SIMD kernel is slower than the scalar kernel for `hum_ratio_from_vap_pres` at 100000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.

## Plain scalar calls

Time per call of the plain SI functions, recorded at head cd3f391d (before any uncertain-number code), so that a later change can be compared with it.

Rerun from the repository root: `cargo bench --offline --locked --bench plain_calls` (add `-- --quick` for a short run).

Method: the default build (no `simd` feature) with `rustc 1.100.0 (0ef1bc386 2026-11-09)`. Call k uses t_dry_bulb = -20 + 60 * (k % 1000) / 1000 degC; `calc_from_rel_hum` also uses rel_hum = 0.5 and pressure = 101325 Pa. The harness reads the clock around a loop of 2,000,000 calls and divides by the number of calls. It reports the median of 7 runs. Inputs and results pass through `black_box`.

- `sat_vap_pres`: 49.1 ns per call.
- `calc_from_rel_hum`: 14336.1 ns per call.

x86_64, 2 logical CPUs. Numbers vary per machine and run; the gate does not compare them.
