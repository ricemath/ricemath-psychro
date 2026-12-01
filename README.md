# ricemath-psychro

Psychrometric functions (properties of moist air) in Rust: saturation vapour pressure,
dew point, wet bulb, humidity ratio, enthalpy, volume, standard atmosphere, and the conversions
between them, in SI and IP units. 45 functions, portable math through `libm`, no unsafe code. The Python package
(`ricemath-thermo`) is in the repository ricemath-thermo-python.

## Status: release candidate 0.1.0, not published

Nothing is on crates.io yet. The owner does the first publish of each name; the steps
are in `docs/release-checklist-0.1.md` (repository only). This is an alpha release.

What the repository measures (the gate, `tools/gate.sh`, and `validation-report.json`):

- 10,404 fixture rows over the 45 functions were replayed, and all passed at the tolerances
  written in the specs. The rows come from a 50-digit calculation of the same formulas (route O),
  from PsychroLib (X), from the table values in the PsychroLib tests (T), from CoolProp (M, five
  functions, SI), and from inverse, limit and SI-against-IP checks.
- The largest difference between the code and the 50-digit calculation of each output is in
  `docs/accuracy-measured.md`.

What it does not show:

- It does not show that the ASHRAE formulas are right for your use. The model accuracy is
  measured only where table or CoolProp values exist (see below).
- The 50-digit calculation uses the same published coefficients as PsychroLib, so it checks the
  code, not the coefficients.
- Nobody on this project has read the ASHRAE Handbook. It is not certified, approved or endorsed
  by ASHRAE. Check results that matter with a qualified person.

Other files in the repository: `spec/psychro/*.yaml` (the specs), `tests/fixtures/`, `STATUS.md`
(generated), `docs/psy-2-spec-findings.md` and `docs/psy-4-findings.md` (cases where a spec bound
could not be met or a spec text was not good enough), `CHANGELOG.md`.

For the same input bits, successful results are bit-identical on every platform using
IEEE 754 round-to-nearest arithmetic with gradual underflow (the standard Rust floating-point
environment). This applies to `si`, `ip`, `si32`, and `ip32`. The pinned `libm` dependency
uses portable software math with architecture-specific paths disabled. The core does not
use fused multiply-add. `tests/determinism.rs` checks a committed hash of both precisions
over all fixture inputs; this regression check is separate from the independent oracle
and the existing numerical tolerances.

## Embedded use

Disable default features to use the crate without an operating system or allocator:

```toml
[dependencies]
ricemath-psychro = { version = "0.1", default-features = false }
```

This enables `#![no_std]`; the library uses only `core` and the pinned `libm`
dependency and allocates nothing. Both f64 modules (`si`, `ip`) and f32 modules
(`si32`, `ip32`) are available. The f32 API still computes internally in f64, so
controllers with only single-precision hardware perform those operations in software.

```rust
use ricemath_psychro::si32;

let air = si32::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
```

`Error` and `ErrorKind` always implement `core::fmt::Display`. The default `std`
feature preserves `std::error::Error` for `Error`; that implementation is disabled
without `std`. This keeps the existing Rust 1.85 minimum and the std error contract.
Firmware supplies its own entry point and panic handler. The build-only library crate
`tools/no-std-check` demonstrates both f32 unit systems and formatting into a caller-supplied sink:

```sh
rustup target add thumbv7em-none-eabihf
cargo build --offline --no-default-features --target thumbv7em-none-eabihf
cargo build --offline -p no-std-check --target thumbv7em-none-eabihf
```

The gate runs host checks without default features and builds the library and usage crate
for Cortex-M4F/M7 when the target is installed. It prints `SKIPPED` with the reason
when the target is unavailable offline; CI installs the target before running the gate.

## C

A C library on the same core is in `capi/` (static and shared library, generated header
`capi/generated/ricemath_psychro.h`; not published). How to build it, link it and call it:
[docs/c-api.md](docs/c-api.md).
The same C library also builds without the standard library as a static library for Cortex-M4F/M7 (`thumbv7em-none-eabihf`), see the section of `docs/c-api.md`.

## JavaScript and WebAssembly

An ES module `wasm/js/psychro.js` with types sits over the wasm build of the same core. It gives the same bits as the Rust crate and is not published. How to build the module and call it from Node or a browser: [docs/wasm.md](docs/wasm.md).

## The two accuracies

Each spec keeps two accuracy statements apart, because they are different things (the model
statement says "not stated" for the 37 functions that have no table or CoolProp row):

1. **Numerical accuracy**: how closely the code matches the cited formula (checked against a
   30-digit calculation of the same formula).
2. **Model accuracy**: how closely the formula matches reference data. The ASHRAE formulas are
   ideal-gas formulas; the published tests of PsychroLib accept differences from the handbook
   tables of 300 ppm (saturation pressure) up to 1-3% (saturated enthalpy).

## Sources and citations

The formulas and coefficients are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1,
as implemented by [PsychroLib](https://github.com/psychrometrics/psychrolib) (MIT licence).
**Nobody on this project has read the handbook.** Its equation numbers are therefore written
"as cited by PsychroLib". See `PROVENANCE.md` and `NOTICE`.

## How this library is built

Most of the work is done by AI coding agents in an automated factory (SkyBuild), under the
rules in `AGENTS.md`: fixtures come from generator scripts and not from the code under test,
citations are never invented, and sources with copyleft licences are not read. The owner of the
project checks samples at fixed points. Row PSY-1 was written by hand by an agent session on
2026-11-28 (see `PLAN.md`).

## Development

```sh
tools/gate.sh      # fmt, clippy, tests, spec checker, docs (the same steps run in CI)
tools/test.sh      # tests only
python3 -I tools/status.py   # regenerate STATUS.md from the spec files
```

The fixture generator needs Python 3 with `mpmath` and `PyYAML`, and a clone of PsychroLib at
the commit in `PROVENANCE.md`; see `tools/oracle/README.md`. The gate does not run it.

## Licence

`MIT OR Apache-2.0`, at your option. Copyright (c) 2026 Kevin J. Rice. Third-party notices are in
`NOTICE`.

## Docs pages and calculators (row PSY-4)

`tools/build-site.sh` builds the static site in `site/` (open `site/index.html` from a local folder; no server, no network). `cargo run --offline -p docsgen -- check` fails when the committed pages are stale or a link is broken. The numbers in the "How we know it is right" box come from `validation-report.json`, written by `cargo run --offline --release --example validation_report -- validation-report.json wasm/replay-config.json`. `node tools/wasm-replay/replay.js` replays all fixtures through the wasm module. Findings: `docs/psy-4-findings.md`.

## Platforms and when the full test matrix runs

The tests and the fixture replay run on nine targets (`docs/platforms.md` has the table): seven
Linux targets with `cross test --release` (aarch64, armv7, i686, riscv64gc, powerpc64le, s390x
big endian, and x86_64 musl) and native jobs for macOS arm64 and Windows x64. The workflow is
`.github/workflows/cross.yml`.

- The full matrix of nine targets runs on a pushed tag of a major release (`vX.0.0`; before 1.0,
  `v0.Y.0`, because cargo treats a 0.Y change as breaking) and on a manual start
  (`workflow_dispatch`).
- A pull request, and a push to `main` or to a `dev-*` branch, run the short matrix only: Linux x86_64. Linux aarch64
  native is not in it, because the free arm runner of GitHub is for public repositories and this
  repository is private; no free runner is proven.
- `tools/gate.sh` stays on the host target and only checks that `cross.yml` and
  `docs/platforms.md` name the same targets (`tools/check_platforms.py`).
- The ulp numbers of the table come from the JSON artifacts of a run of the full matrix, made by
  `examples/accuracy.rs`; until then the table says `not measured yet`.
