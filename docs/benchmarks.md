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

## Array calls in Python

The Python package takes whole arrays in one call (`python/pyrmathpsychro/_array.py`). This section
measures that call against a Python loop over the single call. Run it with the C library built
(`cargo build --offline --locked --release --manifest-path capi/Cargo.toml`), from the repository root:

```sh
python3 python/bench/array_calls.py
```

Columns: (a) a Python loop over `psy.call`; (b) `call_array` with Python lists; (c) `call_array` with
NumPy arrays; (d) `call_batch` with NumPy input and preallocated output arrays, so the result is not
copied into new arrays. Each time is the median of 7 repeats, with the smallest and the largest of the
repeats, in nanoseconds for each element; the ratio is the median divided by the median of (a). The
functions are `sat_vap_pres` (one input), `hum_ratio_from_vap_pres` (two inputs) and `calc_from_rel_hum`
(three inputs, seven outputs), all in SI units.

Run: 2026-12-29. Processor: x86_64, 8 logical CPUs. Python 3.14.4, NumPy 2.3.5. The script needs NumPy;
without it only column (a) is printed, and the list call (b) is not measured either, because
`call_array` needs NumPy inside the package.

In this run the array call starts to be faster than the loop at 10 elements, for the batch function
`hum_ratio_from_vap_pres` (ratio 0.78 with NumPy arrays), and it is 4 to 6 times faster from 100
elements up; for `sat_vap_pres` it is faster only at 10 to 100 elements, and for `calc_from_rel_hum` it is
not faster than the loop at any size measured in this run (its ratio is 1.0 to 1.3).

| function | size | method | median ns/element | min ns/element | max ns/element | ratio to loop |
|---|---:|---|---:|---:|---:|---:|
| sat_vap_pres | 1 | (a) loop over single call | 12731.0 | 10169.0 | 38792.0 | 1.00 |
| sat_vap_pres | 1 | (b) array call, Python lists | 98430.0 | 85559.0 | 112653.0 | 7.73 |
| sat_vap_pres | 1 | (c) array call, NumPy arrays | 87405.0 | 85552.0 | 89431.0 | 6.87 |
| sat_vap_pres | 1 | (d) batch call, preallocated out | 72406.0 | 70489.0 | 96041.0 | 5.69 |
| sat_vap_pres | 10 | (a) loop over single call | 19478.8 | 9352.7 | 25326.6 | 1.00 |
| sat_vap_pres | 10 | (b) array call, Python lists | 14876.6 | 14455.0 | 17351.5 | 0.76 |
| sat_vap_pres | 10 | (c) array call, NumPy arrays | 14386.6 | 13906.6 | 15178.7 | 0.74 |
| sat_vap_pres | 10 | (d) batch call, preallocated out | 12770.2 | 12337.4 | 14048.2 | 0.66 |
| sat_vap_pres | 100 | (a) loop over single call | 16573.2 | 9119.3 | 21702.3 | 1.00 |
| sat_vap_pres | 100 | (b) array call, Python lists | 10784.9 | 10580.8 | 22170.2 | 0.65 |
| sat_vap_pres | 100 | (c) array call, NumPy arrays | 12963.9 | 12083.9 | 25786.7 | 0.78 |
| sat_vap_pres | 100 | (d) batch call, preallocated out | 11896.2 | 11759.3 | 12406.6 | 0.72 |
| sat_vap_pres | 1000 | (a) loop over single call | 5812.8 | 5794.5 | 10772.4 | 1.00 |
| sat_vap_pres | 1000 | (b) array call, Python lists | 6748.1 | 6675.0 | 7107.7 | 1.16 |
| sat_vap_pres | 1000 | (c) array call, NumPy arrays | 6961.3 | 6507.9 | 8920.6 | 1.20 |
| sat_vap_pres | 1000 | (d) batch call, preallocated out | 6413.0 | 6361.4 | 11226.5 | 1.10 |
| sat_vap_pres | 10000 | (a) loop over single call | 5968.7 | 5931.5 | 8163.5 | 1.00 |
| sat_vap_pres | 10000 | (b) array call, Python lists | 6710.0 | 5932.2 | 7762.9 | 1.12 |
| sat_vap_pres | 10000 | (c) array call, NumPy arrays | 6037.0 | 5752.3 | 7172.3 | 1.01 |
| sat_vap_pres | 10000 | (d) batch call, preallocated out | 5763.3 | 5673.0 | 6505.4 | 0.97 |
| sat_vap_pres | 100000 | (a) loop over single call | 5735.7 | 5453.8 | 8551.1 | 1.00 |
| sat_vap_pres | 100000 | (b) array call, Python lists | 7382.8 | 6391.7 | 8839.8 | 1.29 |
| sat_vap_pres | 100000 | (c) array call, NumPy arrays | 6169.1 | 6109.9 | 6455.0 | 1.08 |
| sat_vap_pres | 100000 | (d) batch call, preallocated out | 6449.4 | 5991.2 | 7144.3 | 1.12 |
| hum_ratio_from_vap_pres | 1 | (a) loop over single call | 7001.0 | 6570.0 | 13774.0 | 1.00 |
| hum_ratio_from_vap_pres | 1 | (b) array call, Python lists | 42804.0 | 39662.0 | 74874.0 | 6.11 |
| hum_ratio_from_vap_pres | 1 | (c) array call, NumPy arrays | 36507.0 | 35427.0 | 39882.0 | 5.21 |
| hum_ratio_from_vap_pres | 1 | (d) batch call, preallocated out | 27859.0 | 26957.0 | 32371.0 | 3.98 |
| hum_ratio_from_vap_pres | 10 | (a) loop over single call | 5865.7 | 5856.3 | 6097.2 | 1.00 |
| hum_ratio_from_vap_pres | 10 | (b) array call, Python lists | 5584.8 | 5008.0 | 6543.2 | 0.95 |
| hum_ratio_from_vap_pres | 10 | (c) array call, NumPy arrays | 4589.9 | 4475.9 | 4841.9 | 0.78 |
| hum_ratio_from_vap_pres | 10 | (d) batch call, preallocated out | 3669.3 | 3513.1 | 4001.4 | 0.63 |
| hum_ratio_from_vap_pres | 100 | (a) loop over single call | 5779.6 | 5692.3 | 5814.0 | 1.00 |
| hum_ratio_from_vap_pres | 100 | (b) array call, Python lists | 1424.7 | 1418.8 | 1579.8 | 0.25 |
| hum_ratio_from_vap_pres | 100 | (c) array call, NumPy arrays | 1258.5 | 1245.1 | 1363.9 | 0.22 |
| hum_ratio_from_vap_pres | 100 | (d) batch call, preallocated out | 1165.8 | 1144.2 | 1255.5 | 0.20 |
| hum_ratio_from_vap_pres | 1000 | (a) loop over single call | 5720.3 | 5658.9 | 5818.3 | 1.00 |
| hum_ratio_from_vap_pres | 1000 | (b) array call, Python lists | 1093.2 | 1083.1 | 1116.0 | 0.19 |
| hum_ratio_from_vap_pres | 1000 | (c) array call, NumPy arrays | 962.7 | 954.4 | 979.7 | 0.17 |
| hum_ratio_from_vap_pres | 1000 | (d) batch call, preallocated out | 941.4 | 939.8 | 947.9 | 0.16 |
| hum_ratio_from_vap_pres | 10000 | (a) loop over single call | 5837.5 | 5757.9 | 5986.5 | 1.00 |
| hum_ratio_from_vap_pres | 10000 | (b) array call, Python lists | 1067.6 | 1058.5 | 1095.9 | 0.18 |
| hum_ratio_from_vap_pres | 10000 | (c) array call, NumPy arrays | 931.3 | 927.8 | 950.5 | 0.16 |
| hum_ratio_from_vap_pres | 10000 | (d) batch call, preallocated out | 932.6 | 927.0 | 1006.4 | 0.16 |
| hum_ratio_from_vap_pres | 100000 | (a) loop over single call | 5879.5 | 5826.5 | 6363.9 | 1.00 |
| hum_ratio_from_vap_pres | 100000 | (b) array call, Python lists | 1094.2 | 1082.7 | 1142.3 | 0.19 |
| hum_ratio_from_vap_pres | 100000 | (c) array call, NumPy arrays | 954.2 | 949.5 | 1006.0 | 0.16 |
| hum_ratio_from_vap_pres | 100000 | (d) batch call, preallocated out | 966.2 | 954.2 | 1042.5 | 0.16 |
| calc_from_rel_hum | 1 | (a) loop over single call | 27490.0 | 26853.0 | 50710.0 | 1.00 |
| calc_from_rel_hum | 1 | (b) array call, Python lists | 76535.0 | 72956.0 | 87043.0 | 2.78 |
| calc_from_rel_hum | 1 | (c) array call, NumPy arrays | 68576.0 | 67490.0 | 73765.0 | 2.49 |
| calc_from_rel_hum | 1 | (d) batch call, preallocated out | 59778.0 | 58838.0 | 68800.0 | 2.17 |
| calc_from_rel_hum | 10 | (a) loop over single call | 26877.2 | 26519.5 | 29525.5 | 1.00 |
| calc_from_rel_hum | 10 | (b) array call, Python lists | 32241.9 | 31798.2 | 34067.3 | 1.20 |
| calc_from_rel_hum | 10 | (c) array call, NumPy arrays | 31767.4 | 31110.2 | 33758.7 | 1.18 |
| calc_from_rel_hum | 10 | (d) batch call, preallocated out | 30500.6 | 29893.8 | 31462.4 | 1.13 |
| calc_from_rel_hum | 100 | (a) loop over single call | 27257.0 | 27048.1 | 27490.7 | 1.00 |
| calc_from_rel_hum | 100 | (b) array call, Python lists | 28161.8 | 27957.3 | 29266.8 | 1.03 |
| calc_from_rel_hum | 100 | (c) array call, NumPy arrays | 27938.7 | 27707.0 | 29489.1 | 1.03 |
| calc_from_rel_hum | 100 | (d) batch call, preallocated out | 27649.4 | 27482.1 | 27786.1 | 1.01 |
| calc_from_rel_hum | 1000 | (a) loop over single call | 27950.0 | 27596.5 | 28314.2 | 1.00 |
| calc_from_rel_hum | 1000 | (b) array call, Python lists | 36025.4 | 28661.4 | 36733.7 | 1.29 |
| calc_from_rel_hum | 1000 | (c) array call, NumPy arrays | 32484.6 | 31685.6 | 37197.0 | 1.16 |
| calc_from_rel_hum | 1000 | (d) batch call, preallocated out | 31374.3 | 31222.0 | 34377.4 | 1.12 |
| calc_from_rel_hum | 10000 | (a) loop over single call | 27692.6 | 27406.2 | 28646.0 | 1.00 |
| calc_from_rel_hum | 10000 | (b) array call, Python lists | 28667.6 | 28195.3 | 34284.9 | 1.04 |
| calc_from_rel_hum | 10000 | (c) array call, NumPy arrays | 28236.4 | 27694.9 | 29128.0 | 1.02 |
| calc_from_rel_hum | 10000 | (d) batch call, preallocated out | 27824.1 | 27571.9 | 33387.6 | 1.00 |
| calc_from_rel_hum | 100000 | (a) loop over single call | 29409.6 | 28332.8 | 33071.7 | 1.00 |
| calc_from_rel_hum | 100000 | (b) array call, Python lists | 30677.1 | 29074.2 | 33488.9 | 1.04 |
| calc_from_rel_hum | 100000 | (c) array call, NumPy arrays | 33269.4 | 29651.2 | 41158.1 | 1.13 |
| calc_from_rel_hum | 100000 | (d) batch call, preallocated out | 30174.8 | 28356.8 | 36771.3 | 1.03 |
