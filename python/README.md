# ricemath-thermo

Verified psychrometric functions (properties of moist air) for Python, on a Rust core
(`ricemath-psychro`). 45 functions in two unit systems. No runtime dependency. Status: row PSY-3
of the ricemath pilot, not published (release 0.1.0 is prepared by row PSY-5; the owner does the first publish).

## Open owner decision: Python names (default used)

**Not decided by the owner yet** (file 24, section 9, point 1). This package uses the plan's
default:

- The main API is snake_case, in `ricemath.thermo.psychro`, with one module for each unit system
  that mirrors the Rust modules `si` and `ip`: `ricemath.thermo.psychro.si.sat_vap_pres(...)`,
  `ricemath.thermo.psychro.ip.sat_vap_pres(...)`. The function names and the parameter names are the
  names of the specs (`t_dry_bulb`, `rel_hum`, `pressure`, ...). The main API is stateless: you pick
  the module, not a setting.
- A compatibility shim, `ricemath.thermo.psychro.psychrolib`, has the PsychroLib names
  (`GetTDewPointFromRelHum`, `CalcPsychrometricsFromRelHum`, ...), the constants `SI` and `IP`, and
  `SetUnitSystem`, `GetUnitSystem`, `isIP`. It is the only module that holds state (the chosen unit
  system, one module variable, as in PsychroLib). Its arguments are positional-only.

Reason: the core has no global unit state (design point P1 of file 24), so a snake_case API with
the unit system in the module name is the native Python form, is typed for each unit system, and
cannot give a wrong answer because another part of the program changed a global switch. The shim
costs one generated file and lets a PsychroLib user move with one changed import line. If the owner
prefers PsychroLib names only, or snake_case only, the change is in `tools/gen_python.py` (it
writes `psychro/si.py`, `psychro/ip.py` and `psychro/psychrolib.py`) and no function is rewritten.

Other names that PSY-3 had to choose (each is a default, change it by one edit of the generator or
of `errors.py`):

| Item | Choice |
|---|---|
| PyPI name, import name | `ricemath-thermo`, `ricemath.thermo` (a namespace: `ricemath/` has no `__init__.py`, so other `ricemath-*` wheels can share it) |
| Native module | `ricemath.thermo._core`, private; functions are `si_<name>` and `ip_<name>` |
| Errors | `ricemath.thermo.errors.PsychroError(ValueError)` with attributes `kind` and `input`, and one subclass for each kind: `OutOfRangeError`, `InconsistentInputsError`, `NoConvergenceError`, `NonFiniteError` |
| State of the three `calc_from_*` | `ricemath.thermo.psychro.MoistAir`, a frozen class with the eight fields, `as_dict()`, equality and pickling. The shim returns the tuple of PsychroLib instead |
| Python floor | 3.9 (`abi3-py39`, the floor of file 02) |
| Version | `0.1.0` |

## Use

```python
from ricemath.thermo.psychro import si, ip, MoistAir, PsychroError

si.t_dew_point_from_rel_hum(25.0, 0.5)             # 13.86... degC
si.t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)   # degC, Pa
state = si.calc_from_rel_hum(25.0, 0.5, 101_325.0) # MoistAir
state.hum_ratio, state.moist_air_enthalpy
ip.sat_vap_pres(77.0)                              # psi

try:
    si.vap_pres_from_rel_hum(20.0, 1.5)
except PsychroError as e:
    e.kind, e.input                                # ("out_of_range", "rel_hum")
```

Every function takes floats and returns a float. NaN, infinity, an out-of-range input and an
impossible combination of inputs raise a `PsychroError` (a `ValueError`); the function never returns
NaN. `help(si.sat_vap_pres)` shows the units, the valid range, the accuracy and the citations of
the specification.

PsychroLib users:

```python
from ricemath.thermo.psychro import psychrolib as psy
psy.SetUnitSystem(psy.SI)
psy.GetTDewPointFromRelHum(25.0, 0.5)
```

## How the package is made

| Path | Content |
|---|---|
| `Cargo.toml`, `src/lib.rs` | The binding crate (PyO3, `cdylib` `_core`, depends on the core crate by path; its own workspace, so the core crate and the Rust gate never see PyO3). Holds `MoistAir` and the error conversion. |
| `src/generated.rs` | One PyO3 function for each function and variant, with its docstring. Generated. |
| `py/ricemath/thermo/` | The Python package: `errors.py`, `_core.pyi` (stubs), `py.typed`, `psychro/` (`si.py`, `ip.py`, `psychrolib.py` are generated). |
| `tests/` | pytest: fixture replay, error mapping, API, shim. |

The generated files come from `tools/gen_python.py`, which reads `spec/psychro/*.yaml` and the
signatures in `src/si.rs` and `src/ip.rs`. Every unit, range, accuracy and citation in a docstring
is copied from a spec, and the citations carry the `read` value of the spec ("read: via ... as
cited by PsychroLib" for every ASHRAE locator). Nothing is typed by hand. `tools/gate.sh` runs
`python3 -I tools/gen_python.py --check`.

Types: `_core.pyi` is the stub of the native module; `py.typed` marks the package as typed;
`mypy --strict` is clean on the stubs and on the pure-Python files.

## Tests

`tools/py_gate.sh` (it must not run on jeltz; run it on wonko in a scratch copy) builds the wheel
in a venv, installs it, and runs `pytest`, `mypy --strict`, `stubtest`, and `cargo clippy -D warnings`
for the binding crate. The fixture replay (`tests/test_fixtures.py`) reads the same 103 fixture files
of `../tests/fixtures/` in place and applies the tolerances of the Rust replay: the tolerance of each
route comes from the spec of the function, and the rows of the findings F2 to F5 use the measured
bounds, read from `../tests/common/findings.rs` itself so that the two suites cannot drift apart.

## Wheels

abi3 wheels (`abi3-py39`: one wheel for each OS and architecture serves CPython 3.9 and later).
The target list of file 16 (B3) is in `../.github/workflows/wheels.yml`: manylinux x86_64 and
aarch64, macOS arm64 and x86_64, Windows x86_64. The sdist is built only by the release workflow. That workflow has not been run
(there is no remote), and only the Linux x86_64 wheel was built, on wonko. Free-threaded wheels
(3.13t) are not offered: they cannot be abi3 (file 02).

## Findings for PSY-2

The core crate needed no change for the binding. Observations for PSY-2, PSY-4, PSY-5 and the owner:

1. **Core: no change needed.** `MoistAir` is `#[non_exhaustive]`; the binding reads its fields and
   builds its own frozen class. `ErrorKind` is `#[non_exhaustive]`: a kind added later reaches
   Python as a plain `PsychroError` (its `kind` text is kept) until `errors.py` gets a subclass.
2. **sdist (PSY-5): solved by a switch at release time.** `maturin sdist` of a binding that depends
   on the core by path (`..`, outside `python/`) cannot pack: in PSY-3 it packed the whole repository
   root, and with the `include` list that PSY-5 gave the core crate it stops with "File ... was
   already added". The core dependency is now `{ path = "..", version = "=0.1.0" }` for development
   and wheels built in the repository. For a release, `tools/py_release_mode.py --release` (run by
   `.github/workflows/release.yml`) rewrites it to `ricemath-psychro = "=0.1.0"` from crates.io, after
   the crate is published, and the sdist then holds `python/` only (24 files, about 50 KB, tested with
   a stand-in registry crate). The release-form sdist with the real crate is untested until the
   first publish. `tools/gate.sh` runs `tools/py_release_mode.py --check` (all versions agree, the
   file is in development form).
3. **Wheel tag.** The Linux wheel built on wonko is tagged `manylinux_2_34` (the glibc of that
   host). The release wheels must come from the manylinux container (`manylinux: auto` in the
   workflow, maturin-action), so that they carry `manylinux_2_17` or similar.
4. **Python floor 3.9 not run.** The wheel is abi3-py39. pytest was run on CPython 3.13 and 3.12
   only (wonko has no 3.9). The pure-Python files use `from __future__ import annotations` and no
   syntax newer than 3.9.
5. **Spec words reach users.** The docstrings copy `behaviour` and `accuracy` text from the specs
   as written, and some of that text speaks to the implementer ("ricemath may use any method that
   meets solver_tolerance", "not yet measured against an implementation (row PSY-2)" in the
   numerical `basis`, which is left out of the docstring, but not the `solver` text). Owner or
   PSY-4: read the spec words once as a user would; the docstrings change when the specs do.
6. **Test coupling to the Rust tests.** `tests/test_fixtures.py` reads the measured bounds of F2 to
   F5 from `../tests/common/findings.rs` with a regular expression and asserts that it finds the 17
   entries; if PSY-2 changes that file's layout the Python test fails loudly rather than loosening.
7. **Not offered:** free-threaded wheels (cannot be abi3), f32, arrays (the S12 rule is the one of
   the core: call the function for each element). A NumPy `ufunc` layer is a later row.
8. **Pending runs.** The wheel workflow has not been run and no macOS or Windows wheel exists.
   `cargo clippy -D warnings` for the binding runs in `tools/py_gate.sh` on wonko, not in
   `tools/gate.sh` on jeltz, because the crates of PyO3 are not in the offline cache of jeltz
   (`gate.sh` runs it when they are).
