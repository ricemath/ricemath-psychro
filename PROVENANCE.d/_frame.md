# Provenance

Status: 2026-11-28, row PSY-1 (specs and fixtures). This file lists where every fact in the
specs and fixtures came from. The plan that requires it is `04-licensing-and-provenance.md`
in the ricemath plan set.

## Statement

The authors did not read, translate or run the source or tests of any LGPL or GPL library
while writing this repository.

## Code sources (read as source code)

| Source | Repository | Commit | Licence | Files read | Use |
|---|---|---|---|---|---|
| PsychroLib | https://github.com/psychrometrics/psychrolib | `3066345dc8cf91bf59134147cf917f982c1fce13` (2023-01-06) | MIT (`LICENSE.txt`, checked at that commit) | `src/python/psychrolib/__init__.py`, `tests/test_psychrolib_si.py`, `tests/test_psychrolib_ip.py`, `tests/conftest.py`, `paper/paper.md` | Function list, constants, equation locators, test values, a reference implementation that fixtures call (route X) |
<!-- parts -->

| libm | https://github.com/rust-lang/compiler-builtins | crates.io `libm` 0.2.16 (pinned in Cargo.lock) | MIT (`LICENSE.txt` and Cargo.toml checked in cached 0.2.16 package) | Cargo.toml, LICENSE.txt; build.rs and src/math/exp.rs, src/math/log.rs, src/math/generic/scalbn.rs, src/math/pow.rs, src/math/fabs.rs, src/math/generic/fabs.rs, src/math/sqrt.rs, src/math/generic/sqrt.rs, mod.rs for backend selection | Portable math dependency, approved by owner decision 2026-11-28; Go port in go/internal/libm |

PsychroLib's `LICENSE.txt` is the MIT licence, `Copyright (c) 2018-2020 The PsychroLib
Contributors`. The Python file also says `Copyright (c) 2017 ASHRAE Handbook - Fundamentals for
ASHRAE equations and coefficients`. Both lines are in `NOTICE`.

## Programs that produced reference numbers (run, source not read)

| Program | Version | Licence | Use |
|---|---|---|---|
| Python `mpmath` | recorded in each fixture header | BSD-3-Clause | High-precision oracle (route O) |
| CoolProp | recorded in each fixture header, if present | MIT | Other-model route M |

## Papers and books

| Work | Read? | Use |
|---|---|---|
| Meyer, D. and Thevenard, D. (2019), PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air, Journal of Open Source Software 4(33), 1137, doi:10.21105/joss.01137 | Yes, the Summary section, as the copy `paper/paper.md` in the PsychroLib repository at the commit above, on 2026-11-28 | Names the library, the sources it is based on, and its test approach |
| ASHRAE Handbook - Fundamentals (2017), chapter 1 | **No.** Nobody on this project has the book | Equation numbers are written "as cited by PsychroLib" (`read: via` in the specs). No locator was written that was not read in PsychroLib |
| ASHRAE Handbook - Fundamentals (2009) | **No** | Same: cited by PsychroLib for the degree of saturation |
| Oke, T. R. (1987), Boundary Layer Climates | **No** | Cited by PsychroLib for the vapour pressure deficit; the spec also gives the definition |
| Hess (1959), Introduction to Theoretical Meteorology; Stull (2000), Meteorology for Scientists and Engineers | **No** | Cited by PsychroLib for sea level pressure |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | Interface facts only | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |

Open sources that the plan names (U.S. Standard Atmosphere 1976, IAPWS releases, Wexler's NBS
papers, Stull's free online text) were not read in row PSY-1. They are listed in `PLAN.md` as
work for the checkpoint, and no spec cites them.

## Rules for later rows

1. Do not read or cite a code source that is not in the table above without adding it here first.
2. Do not read the source or tests of GPL, LGPL, AGPL or CeCILL code, or code with no licence.
3. A citation changes from `via` to `direct` only when a named person has read the source.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/release-ci.yml | 2026-12-20 | df8fada7bfd0d2a1db1da17ad87ca76667f0a3b75bec23892f6b36eb9f967a89 | docs/sources/ci-template/release-ci.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/wheels.yml | 2026-12-20 | 626d48c36c4c6a75f199252cea134537c4fbcc4270ebd422bc21bd75dbe2bc60 | docs/sources/ci-template/wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-20 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci-template/c-release.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-20 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
