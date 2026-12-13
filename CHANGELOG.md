# Changelog

All notable changes to `ricemath-psychro` (Rust crate) and of its Python package
`pyrmathpsychro` are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/).
Until 1.0, a change of the minor number may change the API.

## Unreleased

- Gate unsafe SIMD kernels behind the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

## [0.1.1] - 2026-12-08

- README for users of the crate.
- Python package `pyrmathpsychro` 0.1.1: the compiled pyo3 module and the ctypes layer in one wheel, with all 45 functions, states and batch calls in f64 and f32, and the module `pyrmathpsychro.psychrolib` with the PsychroLib names. It is the first release of the Python package and is built after the crate release of the same version.

## [0.1.0] - unreleased

Nothing of 0.1.0 is published yet. The owner does the first publish of each name
(`docs/release-checklist-0.1.md`). The date is written when the tag is made.

### Added

- Rust crate `ricemath-psychro`: 45 psychrometric functions, each with an SI and an IP variant
  where the quantity exists in both (modules `si` and `ip`). No unsafe code in default builds
  and no global state. Errors carry a kind (`out_of_range`, `inconsistent_inputs`,
  `no_convergence`, `non_finite`) and the name of the input; no function panics on any input.
- Specifications of the 45 functions (`spec/psychro/`), with the two accuracies kept apart:
  numerical accuracy (code against the formula) and model accuracy (formula against reference
  data).
- Validation, as measured by the repository's own gate at the commit of the tag: 10,404 fixture
  rows over 45 functions, all passed at the tolerances of the specs (`validation-report.json`).
  The routes are a 50-digit oracle (O), PsychroLib values (X), table values of the PsychroLib tests
  (T), CoolProp values (M, five functions, SI), inverse (I), limit (L) and SI against IP (U).
  Measured numerical accuracy: `docs/accuracy-measured.md`.
- Static documentation pages and a WebAssembly calculator for each function (`site/`, built by
  `tools/build-site.sh`; not part of the crates.io package or the wheels).
- JavaScript module `wasm/js/psychro.js` with hand-written types (`@ricemath/psychro`, private, not published): f64 and f32 calls; every fixture input gives the bits of the native build.
- C library `ricemath-psychro-capi` (`capi/`, not published): every function in SI and IP, f64 and f32, with a generated header, a fixture replay in C, a thread test and `docs/c-api.md`.
- C library without the standard library: `capi/` builds as a static library for Cortex-M4F/M7 (`thumbv7em-none-eabihf`); the gate checks the header freestanding and against the exported symbols.
- Release workflow with trusted publishing (`.github/workflows/release.yml`).

### Known limits

- The formulas and coefficients are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1,
  as implemented by PsychroLib (MIT). Nobody on the project has read the handbook: its equation
  numbers are written "as cited by PsychroLib". The oracle shares PsychroLib's published
  coefficients, so the tests check the code and not the coefficients; the independent checks on
  the model are the table values (T) and CoolProp (M, 5 functions).
- Cases where a spec bound could not be met as written are in `docs/psy-2-spec-findings.md`
  (F1 to F9) and `docs/psy-4-findings.md` (G1 to G7).
- Wet bulb from humidity ratio in hot humid states (finding H9): for a state whose wet bulb would
  lie above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2,
  101325 Pa), `t_wet_bulb_from_hum_ratio` and the functions that use its solver give the same
  result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there: a
  wet bulb cannot be above the boiling point of the pressure. There is no cap on purpose; the
  match with PsychroLib is the rule for 0.1.
- This is an alpha release. It is not certified, approved or endorsed by ASHRAE, and it is not a
  substitute for a check of the result by a qualified person.
