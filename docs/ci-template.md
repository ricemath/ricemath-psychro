# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files come from ricemath/ricemath-roots at commit `15fc77b485c44db343662499f8178473234f911f`.
The original files are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-psychro` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-psychro-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_psychro_capi` | all three |
| `LIB_HEADER` | `ricemath_psychro.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-psychro-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathpsychro` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_bits` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## Package test

The jobs `native`, `musl` and `emulated` of `release-ci.yml` run `cargo package --no-verify --allow-dirty --locked`
with `--config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'`, check that there is exactly one
`.crate` file, unpack it in a new folder, copy `vendor/generated/num-core` into it (for this test only; the core
is not on crates.io yet) and run `cargo test --release` there. The other crates keep their tests
(`--workspace --exclude "$LIB_CRATE"`). On Windows the folder goes through `cygpath -u`. The emulated jobs use
`cross test --release --target <target>` with `CROSS_CONFIG` set to the full path of `.github/cross.toml`.
`capi/tests/release_ci_package.rs` checks this text.

## Wheel replay

Build the C library before the wheel. Put it in `pyrmathpsychro/_lib/`.
Run the ctypes and pyo3 replay tests from outside the checkout.
Use `fixture_bits.txt` from the wasm example as the reference.
Keep the existing PyPI publish job.

## crates.io

This change keeps the existing `release.yml`.
It does not change the crates.io publish process.
