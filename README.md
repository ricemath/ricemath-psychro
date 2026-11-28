# ricemath-psychro

Verified psychrometric functions (properties of moist air) in Rust: saturation vapour pressure,
dew point, wet bulb, humidity ratio, enthalpy, volume, standard atmosphere, and the conversions
between them, in SI and IP units. A Python package on top of the Rust core is planned.

## Status (2026-11-28): specifications and fixtures only

**There is no implementation and no release.** This repository holds the result of the first
planned step (row PSY-1):

- `spec/psychro/*.yaml`: one specification for each of the 45 functions (signature, units,
  validity ranges, formula, citations, behaviour, two accuracies, validation routes, edge cases).
- `tests/fixtures/`: reference values produced by committed scripts (a high-precision oracle,
  PsychroLib, published test values), each file with a header that names its generator.
- `tools/speccheck/`: the checker for the spec format (a Rust workspace member).
- `tools/oracle/`: the Python scripts that produce the fixtures and the spec files.

The crate `ricemath-psychro` exists as an empty library (`src/lib.rs` has documentation only).
It is not on crates.io and `publish = false` is set. Nothing here should be used for engineering
work yet.

## What "verified" will mean

Each function will carry two accuracy statements, because they are different things:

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
