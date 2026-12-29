# Release notes

This file lists what is new in each release of `ricemath-psychro`, for people who use it.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the Rust crate
follows [Semantic Versioning](https://semver.org/).
Before version 1.0, a change of the minor number can change the API.

## Unreleased

- Python: `python/bench/array_calls.py` measures the array call against a Python loop over the single call (sizes 1 to 100000, three functions); the results and the command are in `docs/benchmarks.md`, "Array calls in Python".
- Fortran: the page has a complete example program with its output and the compile command; the new test `tools/test_fortran_readme.sh` compiles it, runs it and compares the output with the page.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation, and the Languages line links to it.
- C library: the shared library records its own name (`libricemath_psychro_capi.so` on Linux, `@rpath/libricemath_psychro_capi.dylib` on macOS), so a program finds it where it is installed and not in the build folder.
- Perl: the distribution `perl/LICENSE` has the full Apache-2.0 text in place of the web pointer, and the new test `perl/t/23-licence.t` checks it.

- Release build: the Python source package is built by `tools/python/build_sdist.sh`, which moves the licence files out of `python/` while maturin runs. The release workflow no longer copies them first.

- JavaScript (wasm): six binary64 bulk functions in SI and IP via `psy.bulk`, optional named statistics, reusable chunks and native merge via `psy.statistics`. Existing scalar calls stay unchanged; rejected options retain C status code 11.
- C#, Go C bridge and Java: six binary64 bulk functions in SI and IP with named statistics, native merge, optional output storage, first-row offsets and C status codes.

- R, MATLAB and Octave, Fortran: the six bulk functions have a bulk call with optional statistics (summary, limits, histogram, groups, first row, no stored column) and a merge function: R `psychro_bulk` and `psychro_bulk_merge`, MATLAB `ricemath_psychro_bulk` and `ricemath_psychro_bulk_merge`, Fortran `psychro_bulk_<function>_si`, `psychro_stats_init` and `psychro_stats_merge`. The C library calculates the statistics, and a rejected call gives its status code. Ada, Perl, COBOL and Excel do not have them yet (`languages_missing` in `docs/bulk-facts.json`).
- Documents: a [bulk data guide](docs/guide/bulk-data.md) (one column, failed rows, chunks, threads, statistics) with an example that the gate runs, and `docs/bulk-facts.json` with the counts and the measured times of the bulk calls. A gate check (`tools/check_bulk_facts.py`) compares the counts with the code.
- C library, WebAssembly and Python: the new function `air_state` gives the whole state of moist air in one record from the dry bulb, one of relative humidity, dew point or wet bulb, and the pressure. C: `rm_psychro_air_state_si` and the struct `rm_psychro_air_state` in the new header `ricemath_psychro_whole_task.h`. WebAssembly: `air_state({ t_dry_bulb, rel_hum | t_dew_point | t_wet_bulb, pressure })`. Python: `air_state(t_dry_bulb, rel_hum=..., pressure=...)` and the frozen class `AirState`. The other languages do not have it yet.
- Help text and links (pilot for all libraries): the crate, the Python package and the npm package have `ricemath.com/psychro` as homepage, and the three READMEs link to the page of their language. `tools/gen_help.py` writes the help text of each public function (units, ranges, one example from the oracle fixtures, the page address) into the docstrings that `help()` shows (`psychrolib.pyi` and `generated/help.py`) and into comment blocks of `wasm/js/psychro.d.ts`; the gate runs it with `--check`. The recipe for the next library is `docs/help-text-recipe.md`. No result changes.
- C and Python: the bulk calls give the statistics of their results. C has `rm_psychro_<function>_<si|ip>_batch_stats` for the six bulk functions, with `RmBatchStats` (its first field is its size), `rm_psychro_stats_init` and `rm_psychro_stats_merge`. Python `call_array` and `call_batch` take `summary`, `limits`, `histogram`, `groups`, `first_row` and `values=False` and give a `BulkStatistics` with `merge`. The calls without statistics do not change.
- Rust: the new module `whole_task` has `air_state` (the whole state of moist air in one `AirState` record from the dry bulb, one of relative humidity, dew point or wet bulb, and the pressure; SI units only) and `air_state_u` (the same with a standard deviation for each field). The other languages do not have them yet.
- Continuous integration and the gate: the gate and the jobs `native`, `musl` (Alpine) and `emulated` of `release-ci.yml` now test the crate package as a user gets it (unpacked, with no python3, node or git); the tests that read files outside the package or start other programs stay in the repository and are not in the package.
- Ada: the gnatcheck step of the gate now finds the tool in `$HOME/.local/opt/gnatcheck/gate-bin` and no longer skips it where the tool is installed. The rules file has four rules (the complexity limit stays 20). Two subprograms above the limit (`Differentials.Evaluate`, `Uncertainty.Apply`) are divided into private helpers; no result changes.
- Rust: the six bulk functions have a `_values_stats` form (for example `batch::moist_air_enthalpy_values_stats`) that gives `bulk::BulkStatistics` (summary, limits, histogram, groups) of the results in the same pass, with an optional result column and a first row number for chunks. The `_values` functions are unchanged.
- Rust API change (for release 0.2.0): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of the ricemath libraries (`ricemath_core::measured`, alias `num_core`), so a measured value of one ricemath library goes into another one with no conversion. The paths in this crate stay the same, and `Fraction` is now exported, so `Measured::from_fraction` gives an input with no uncertainty. `Measured::new` now returns the shared `num_core::measured::UncertainError`; `From` changes it into `UncertainError` of this crate with `?`, with the same text as before. `WarningKind` has one more variant, `OutsideCalibration`, that this crate does not use. `Unavailable` no longer implements `core::error::Error`. No result, warning or error text changes.
- Continuous integration: the gate on GitHub runs for pushes to `main`, `dev-*` and `release/**` branches, for tags and for pull requests, not for each task branch (task branches are checked on the developer's computer before the merge).
- Go, Ada, WebAssembly (JavaScript) and the Excel add-in: the 8 comfort and air process functions with an uncertainty (`mix_streams_u`, `coil_loads_u`, `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`); before, only Rust and the C-based languages had them.
- Python: `notebooks/first_steps.ipynb` is a first-steps notebook for `pyrmathpsychro`: install, dew point, moist-air state, standard atmosphere, an error, a loop table and an exercise. Its outputs are checked against the package by `tools/check_notebook.py`.
- LibreOffice Calc: the new folder `libreoffice/` makes one extension file (`.oxt`) with 43 Calc functions (`PSYCHRO_...`, IP units) over the C library. `tools/gen_libreoffice.py` writes the sources; `tools/build_oxt.py` makes the file with fixed times, so two builds are equal.
- C library, Python, C#, Java, R, Fortran and MATLAB/Octave: the 8 comfort and air process functions with an uncertainty (`mix_streams_u`, `coil_loads_u`, `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`) are in the header `ricemath_psychro_comfort_uncertain.h` (`_f32` forms for the six comfort functions) and in each language. COBOL does not have them (reason on its page); Perl and Excel do not have them (reasons on their pages).
- The gate step "Ada: gnatcheck" prints each finding (file, line, column and rule text) from `gnatcheck.out` when it fails, and deletes an old `gnatcheck.out` before it runs.
- MATLAB and Octave have the forms with an uncertainty of all 172 functions of the C header `ricemath_psychro_uncertain.h` (`ricemath.psychro.sat_vap_pres_si_u` and others, written by `tools/matlab/gen_mex.py`; the correlated `_propagate` forms are not bound). A new Octave coverage test reads the C header and fails with the name of a missing function.
- Java: `java/README.md` now gives both the SI and IP units for each two-form function; previously it listed IP units (`degF`, `psi`, `lb/lb`, `Btu/lb`, `ft3/lb`, `ft`) as "(SI form)".
- Perl has the forms with an uncertainty of all 172 functions of the C header `ricemath_psychro_uncertain.h` (`sat_vap_pres_si_u` and others, in `Math::RiceMath::Psychro::Uncertain`, written by `tools/gen_perl_uncertain.py`). A new test reads the C header and fails with the name of a function that is not there.
- The Excel add-in has the 12 comfort functions and the 20 air process functions of the C library (`PSYCHRO.HEAT_INDEX_F`, `PSYCHRO.MIX_STREAMS`, `PSYCHRO.SI_MIX_STREAMS` and others). The JavaScript package has the members `comfort` and `process`. A new test reads the C header and fails with the name of a function that is not in `excel/`.
- Ada has `Humidex_From_Rh`, and the wasm module has the 20 air process functions (`psy_process_call`, `_si` and `_ip`). New coverage tests read the C header and fail with the name of a function that is not in `wasm/` or `ada/`.
- The user pages of Python, C#, Java, Perl, R, Fortran, COBOL and MATLAB/Octave list the 44 comfort and air process functions of the C library (generated from the C header by `tools/gen_comfort_pages.py`), and `docs/pages/functions.md` names each one.
- Python: the workflow `wheels.yml` builds a source package that needs no built C library, and wheels for free-threaded Python 3.14t (artifacts `extra-...`; nothing is published).
- Rust has a `process` module for air-conditioning processes: mixing of two streams (with a fog flag), coil loads, steam and adiabatic humidifiers, the bypass factor, and uncertainty forms for mixing and coil loads. SI and IP.
- Rust: the new module `comfort` has the heat index, wind chill and humidex, with `f32` forms, fitted ranges, `_or_air` forms and `_u` forms with an optional fit uncertainty. Present functions do not change.
- MATLAB and Octave, R, Fortran and COBOL bind the 44 comfort and air process functions of the C library (generated from the C header). The Excel XLL does not have them yet.
- C library: 44 new functions for the comfort indices and the air processes (`capi/generated/ricemath_psychro_comfort.h`). Process results are caller-owned structs. Other languages follow in later tasks.
- Go and Ada have the comfort indices and air processes; the wasm module has the 12 comfort functions (`psy_comfort_call`), with 32-bit forms. The Excel add-in does not yet.
- C archives: Windows on ARM64, and Linux and Windows builds for x86-64-v3 and x86-64-v4 (the normal archive stays baseline).

- Python has `call_array` and `call32_array`: they take arrays (NumPy, strided, f32, pandas Series) and return value arrays and status codes. NumPy is an optional extra: `pip install pyrmathpsychro[numpy]`.

- C# methods accept `Measured` numbers under the same names, with a result that holds the value, standard deviation, gradient and warnings. Plain calls do not change.
- C# and .NET: the NuGet package `RiceMath.Psychro` holds the C library for six platforms, so `dotnet add package RiceMath.Psychro` is all a .NET user needs. A `v*` tag publishes it after tests from the package pass on each platform.
- Six Rust batch functions have `_values` forms with plain values and separate status codes; C has binary64 and binary32 batch forms, and Python uses bulk calls for these functions.

- Python and R calls accept optional measured numbers under the same names, preserve shared measurement correlations, and report nearby limits and unavailable outputs. Plain calls do not change.
- Java methods accept `Measured` inputs under the same names, with gradients, optional correlations, visible warnings and per-output availability. Plain calls keep their signatures and results.

- The fast batch calculations can use SIMD (several numbers in one CPU step). This is an opt-in feature named `simd`. The default build does not use it, and the crate still has no unsafe code in the default build.
- A new test pins the plain function signatures and results, so that a later change for numbers with an uncertainty cannot change a plain call. A new benchmark records the time per call of `sat_vap_pres` and `calc_from_rel_hum`. No library code changes.

- Go: each function of `System` has a form with `U` at the end of its name (one `Measured` for each input) and a form with `Propagate` (slices and a correlation matrix). They return the value with its standard deviation, gradient, warning or reason when an output is not available. Plain calls do not change.

## Python package 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-24

## [0.1.2] (Rust crate)

- Version number set to 0.1.2.

## Python package 0.1.1 - 2026-12-13

First release of `pyrmathpsychro` on PyPI.

- All 45 functions, the moist-air states and the batch calls, in f64 and in f32 (32-bit) numbers.
- One wheel holds the compiled module and a layer that calls the C library, so you install one package.
- The module `pyrmathpsychro.psychrolib` offers the function names of PsychroLib, so code written for PsychroLib needs few changes.

## JavaScript package 0.1.0 - 2026-12-11

First release of `@ricemath/psychro` on npm.

- The functions run as WebAssembly, with f64 and f32 calls.
- The package has TypeScript types.
- Results are the same, bit for bit, as the Rust crate gives for the same inputs.

## [0.1.1] - 2026-12-08 (Rust crate)

- A README written for users of the crate.

## [0.1.0] - 2026-12-08 (Rust crate)

First release of the Rust crate `ricemath-psychro` on crates.io.

- 45 psychrometric functions. Each one exists in SI units (module `si`) and, where it makes sense, in IP units (module `ip`). The modules `si32` and `ip32` do the same with f32 numbers.
- No unsafe code in the default build, no global state, and no function panics on any input.
- An error tells you its kind (`out_of_range`, `inconsistent_inputs`, `no_convergence` or `non_finite`) and the name of the input that caused it.
- Tests with 10,404 fixture rows (test cases with reference values) over the 45 functions all pass. The references come from a 50-digit calculation, from PsychroLib, from published table values and, for five functions, from CoolProp. The measured accuracy is in `docs/accuracy-measured.md`.
- Static pages and a WebAssembly calculator for each function (`site/`).
- The C library `ricemath-psychro-capi` (`capi/`) has every function in SI and IP, in f64 and f32, with a header and `docs/c-api.md`. It also builds without the standard library for Cortex-M4F and M7 chips. It is in this repository only, not in a package registry.

### Known limits

- The formulas and coefficients are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1, as implemented by PsychroLib (MIT). Nobody on the project has read the handbook, so its equation numbers are written "as cited by PsychroLib". The tests check the code against the same published coefficients. The table values and CoolProp give an independent check of the formulas.
- For a state whose wet bulb would be above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2, 101325 Pa), `t_wet_bulb_from_hum_ratio` and the functions that use it give the same result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there. There is no cap on purpose.
- This is an alpha release. ASHRAE does not certify, approve or endorse it. It does not replace a check of the result by a qualified person.

## Native calls with uncertainty

Ada and Fortran accept measured inputs under their existing function names.
COBOL adds generated `-U` paragraphs. Results include gradients, correlation
support and a note for each output. Plain calls do not change.
