# Install pyrmathpsychro

## Requirements

The package needs Python 3.11 or newer (`requires-python = ">=3.11"`).
Each wheel has the `cp311-abi3` tag, so one wheel works on all Python versions from 3.11.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Install on Linux and macOS

1. Make a virtual environment: `python3 -m venv .venv`
2. Activate it: `. .venv/bin/activate`
3. Install the package: `pip install pyrmathpsychro`

## Install on Windows

1. Make a virtual environment: `py -m venv .venv`
2. Activate it in PowerShell: `.venv\Scripts\Activate.ps1`
3. Install the package: `pip install pyrmathpsychro`

## Check the installation

Run this code:

```python
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(f"{result['t_dew_point']:.2f} degC")
```

The code prints this line:

```text
13.86 degC
```

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow builds no source distribution, so you build from the repository.
You need Git, Python 3.11 or newer and the `stable` Rust toolchain of `rust-toolchain.toml`.
The Python extension needs Rust 1.85 or newer.

These commands are for Linux.
On macOS, the library file name ends in `.dylib` instead of `.so`.

1. Get the source: `git clone https://github.com/ricemath/ricemath-psychro`
2. Go into the folder: `cd ricemath-psychro`
3. Make a virtual environment and activate it.
4. Install the build tool: `pip install "maturin>=1.8,<2"`
5. Build the C library and the wheel:

```sh
cargo build --release --locked -p ricemath-psychro-capi
mkdir -p python/pyrmathpsychro/_lib
cp target/release/libricemath_psychro_capi.so python/pyrmathpsychro/_lib/
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cd python
maturin build --quiet --release --offline --locked -j 2 -o ../target/wheels
```

6. Install the wheel: `pip install ../target/wheels/pyrmathpsychro-*.whl`

## Use a C library that you built

The environment variable `RICEMATH_PSYCHRO_LIB` gives the path of the C library.
When you set it, the package loads only that file.

1. Build the library in the source folder: `cargo build --release --locked -p ricemath-psychro-capi`
2. Set the variable: `export RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so"`

The library file name depends on the system:

- Linux: `libricemath_psychro_capi.so`
- macOS: `libricemath_psychro_capi.dylib`
- Windows: `ricemath_psychro_capi.dll`

Without the variable, the package first looks in the `_lib` folder of the package.
Then it looks in the `target/release` folder of a source checkout.

## When no library is found

The import raises `LibraryNotFoundError`, which is a subclass of `OSError`.
The message shows the value of the variable and the two default paths:

```text
library not found: RICEMATH_PSYCHRO_LIB=None; wheel <wheel path>; default <default path>
```

## Uninstall

Run `pip uninstall pyrmathpsychro`.
