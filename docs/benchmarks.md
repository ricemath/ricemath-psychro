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

Measures all six SI batch functions with a scalar loop, old Result outputs and new value/status outputs. Both batch forms run with plain scalar kernels and with SIMD kernels. Old means the current Result compatibility API, which calls the new value/status path; it is not a historical binary.

Lane k of n uses t_dry_bulb = -20 + 60 * k / n degC, hum_ratio = 0.001 + 0.02 * k / n, pressure = 101325 Pa, and vap_pres = 100 + 3000 * k / n Pa, with separate multiplies and adds. Inputs and output storage are allocated before timing. Each way checks every lane against the scalar loop bit for bit before timing. Batch kernels run in separate child processes because selection happens once per process.

Reports median nanoseconds per lane over 7 runs; each run repeats the call to process at least 1,000,000 lanes. Speed-up is scalar loop time divided by new SIMD time. Values are checked bit for bit against scalar calls before timing. Both output arrays are consumed through black_box.

Machine: x86_64, 8 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Batch scalar kernel: scalar; batch SIMD kernel: x86-64-v3 avx2. On targets without SIMD, the latter uses scalar fallback.

| function | lanes | scalar loop ns/lane | old plain ns/lane | new plain ns/lane | old SIMD ns/lane | new SIMD ns/lane | loop / new SIMD |
|---|---:|---:|---:|---:|---:|---:|---:|
| moist_air_enthalpy | 10 | 16.149 | 31.373 | 27.926 | 32.622 | 25.670 | 0.629 |
| moist_air_enthalpy | 1000 | 16.847 | 17.292 | 14.119 | 13.946 | 12.254 | 1.375 |
| moist_air_enthalpy | 100000 | 14.656 | 16.885 | 11.176 | 14.298 | 12.387 | 1.183 |
| moist_air_volume | 10 | 15.524 | 25.141 | 22.935 | 58.429 | 26.844 | 0.578 |
| moist_air_volume | 1000 | 19.099 | 14.126 | 12.443 | 19.825 | 14.048 | 1.360 |
| moist_air_volume | 100000 | 18.431 | 14.397 | 13.072 | 17.451 | 17.042 | 1.082 |
| hum_ratio_from_vap_pres | 10 | 13.052 | 27.395 | 37.279 | 37.533 | 28.191 | 0.463 |
| hum_ratio_from_vap_pres | 1000 | 11.210 | 23.424 | 18.645 | 19.302 | 14.518 | 0.772 |
| hum_ratio_from_vap_pres | 100000 | 11.311 | 20.224 | 19.507 | 21.573 | 24.109 | 0.469 |
| t_dry_bulb_from_enthalpy_and_hum_ratio | 10 | 10.502 | 35.052 | 34.486 | 39.302 | 33.117 | 0.317 |
| t_dry_bulb_from_enthalpy_and_hum_ratio | 1000 | 11.589 | 20.596 | 17.137 | 19.003 | 17.022 | 0.681 |
| t_dry_bulb_from_enthalpy_and_hum_ratio | 100000 | 11.576 | 19.730 | 17.109 | 22.818 | 19.592 | 0.591 |
| moist_air_density | 10 | 13.653 | 35.596 | 32.227 | 60.216 | 36.540 | 0.374 |
| moist_air_density | 1000 | 14.901 | 17.143 | 15.248 | 26.290 | 24.625 | 0.605 |
| moist_air_density | 100000 | 15.426 | 17.473 | 15.247 | 40.125 | 35.641 | 0.433 |
| dry_air_density | 10 | 10.382 | 23.765 | 22.076 | 49.560 | 31.047 | 0.334 |
| dry_air_density | 1000 | 11.485 | 13.583 | 12.067 | 15.356 | 15.531 | 0.740 |
| dry_air_density | 100000 | 11.180 | 13.972 | 20.242 | 17.914 | 14.012 | 0.798 |

SIMD kernels below 1.2 times the scalar loop speed (candidates to remove): `moist_air_enthalpy` at 10 lanes, `moist_air_enthalpy` at 100000 lanes, `moist_air_volume` at 10 lanes, `moist_air_volume` at 100000 lanes, `hum_ratio_from_vap_pres` at 10 lanes, `hum_ratio_from_vap_pres` at 1000 lanes, `hum_ratio_from_vap_pres` at 100000 lanes, `t_dry_bulb_from_enthalpy_and_hum_ratio` at 10 lanes, `t_dry_bulb_from_enthalpy_and_hum_ratio` at 1000 lanes, `t_dry_bulb_from_enthalpy_and_hum_ratio` at 100000 lanes, `moist_air_density` at 10 lanes, `moist_air_density` at 1000 lanes, `moist_air_density` at 100000 lanes, `dry_air_density` at 10 lanes, `dry_air_density` at 1000 lanes, `dry_air_density` at 100000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.

## Plain scalar calls

Time per call of the plain SI functions, recorded at head cd3f391d (before any uncertain-number code), so that a later change can be compared with it.

Rerun from the repository root: `cargo bench --offline --locked --bench plain_calls` (add `-- --quick` for a short run).

Method: the default build (no `simd` feature) with `rustc 1.100.0 (0ef1bc386 2026-11-09)`. Call k uses t_dry_bulb = -20 + 60 * (k % 1000) / 1000 degC; `calc_from_rel_hum` also uses rel_hum = 0.5 and pressure = 101325 Pa. The harness reads the clock around a loop of 2,000,000 calls and divides by the number of calls. It reports the median of 7 runs. Inputs and results pass through `black_box`.

- `sat_vap_pres`: 49.1 ns per call.
- `calc_from_rel_hum`: 14336.1 ns per call.

x86_64, 2 logical CPUs. Numbers vary per machine and run; the gate does not compare them.

## Calls with statistics

The `_values_stats` functions call the unchanged `_values` code for each chunk of 64 rows and then record each row in the statistics. The `_values` functions and the plain batch functions have no changed line in this row (`git diff` of `run_values`, `compute` and the kernels is empty), so their result bits and their time are those of the base. The benches of the repository (`cargo bench --offline --locked --bench batch`, default build) were run on the base text of `src/batch.rs` and on this head, one run each, on a shared machine with 2 logical CPUs. The column "new plain ns/lane" for 18 function and lane-count pairs had a mean head/base ratio of 1.18 (range 0.75 to 1.84). The spread is run noise: the pairs run in both directions, the 10-lane rows vary most, and the two runs were not repeated. This run therefore cannot show the 3 % limit as met or broken. The only change to code that a plain call reaches is the text of `BatchError`'s `Display`; the kernels, `run_values` and `compute` have no changed line. A quiet-machine repeat with `--quick` and several runs is still needed to measure the 3 % limit.

### Repeat of the 3 % check for calls with no statistics

The bench `batch` was built from the text of `src/batch.rs` before the statistics were added (base) and from the head, and each binary ran 7 times in turn, with the default build, on a 4-logical-CPU machine that was otherwise idle. For each of the 18 pairs of function and lane count the table column "new plain ns/lane" has the median of the 7 runs. The mean of the 18 ratios head / base is 0.997, so the plain call is not slower than 3 %. Single pairs vary from 0.907 to 1.129 (the 10-lane rows vary most), which is run noise: the pairs fall on both sides of 1. The limit of 3 % is not changed. The times of `docs/bulk-facts.json` are the medians of the 7 head runs at 1000 and 100000 rows (loop and plain bulk call); the file has no machine name.
