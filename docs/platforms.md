# Platforms

The library depends on `libm` for elementary math functions and `ricemath-core` for measured
values, uncertainty calculations, and batch statistics. This page lists the targets that the
workflow `.github/workflows/cross.yml` tests, and what each target measured.

## When the full matrix runs

The workflow has two sets of jobs.

- The full matrix of the nine targets in the table below runs on a pushed tag of a major release
  and on a manual start (`workflow_dispatch`). A major release is `vX.0.0`; before 1.0 it is
  `v0.Y.0`, because cargo treats a change of 0.Y as a breaking change.
- A pull request, and a push to `main` or to a `dev-*` branch, run the short matrix only: Linux x86_64 (job `short`, one
  `cargo test --release`). Linux aarch64 native is not in the short matrix: the free arm runner of
  GitHub is for public repositories, this repository is private, and no free runner is proven, so
  it is left out. The aarch64 target is tested in the full matrix (cross, under emulation).

The local gate `tools/gate.sh` stays on the host target. It does not build any of these targets.
It runs `tools/check_platforms.py`, which checks that `cross.yml` and the table below name the
same targets.

## How each target is tested

- Seven Linux targets: `cross test --release` (cross-rs, with emulation) from a Linux runner.
- `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`: `cargo test --release` on a native runner
  (macOS arm64 and Windows x64).

The test run is the whole test run of the crate: the unit tests and the full fixture replay with
the tolerances of the specs (`accuracy.numerical`), also the fixtures of the other routes.

## The table

The columns "tests passed" and "largest ulp error" say `not measured yet` until a run of the full
matrix has written the artifacts. Nothing in them is typed by hand.

| target | tests passed | largest ulp error |
|---|---|---|
| `aarch64-unknown-linux-gnu` | not measured yet | not measured yet |
| `armv7-unknown-linux-gnueabihf` | not measured yet | not measured yet |
| `i686-unknown-linux-gnu` | not measured yet | not measured yet |
| `riscv64gc-unknown-linux-gnu` | not measured yet | not measured yet |
| `powerpc64le-unknown-linux-gnu` | not measured yet | not measured yet |
| `s390x-unknown-linux-gnu` | not measured yet | not measured yet |
| `x86_64-unknown-linux-musl` | not measured yet | not measured yet |
| `aarch64-apple-darwin` | not measured yet | not measured yet |
| `x86_64-pc-windows-msvc` | not measured yet | not measured yet |

`s390x-unknown-linux-gnu` is big endian; the other eight targets are little endian.

## Where the numbers come from

- Job `full` of `cross.yml` makes one JSON artifact for each target, named
  `platform-<target>`. The file `platform-<target>.json` holds the tests passed (the sum of the
  `test result` lines of the `cargo test` log of that target) and the accuracy numbers.
- The accuracy numbers come from the existing example `examples/accuracy.rs`, run on the target
  as `cargo run --release --example accuracy -- --json PATH --target <target>` (with `cross run`
  for the cross targets). The example replays every oracle fixture file (route O, a 50-digit
  mpmath calculation) and, besides the Markdown table of `docs/accuracy-measured.md` on standard
  output, writes the largest error in ulp (one unit in the last place of the expected value) and
  the largest relative error of each function to the JSON file. Oracle rows whose expected value
  is 0 are not counted in the ulp figure. "Largest ulp error" in the table is the largest of all
  functions; the figure of each function is in the JSON file.
  Where the expected value is close to 0 (a sum that cancels), an absolute error that the spec
  allows is a huge number of ulp; the spec bound is `abs + rel * |expected|`, and the example run
  already checks every row against it. Read the ulp figure together with the relative error in
  the JSON file.
- To fill the table: take the run of the full matrix started from `workflow_dispatch` (or the run
  of the release tag) and read the job `table`, which prints the rows with
  `python3 -I tools/platform_report.py table <folder of the artifacts>`. Put those rows into the
  table above. Do not change the first cell of a row.

## Why results can differ by a few ulp

The library calls the math functions of the platform (`exp`, `ln`, `powf`), and the platform math
library (glibc, musl, the macOS system library, the Windows C runtime) does not give the same last
bit on every platform; also 32-bit x86 and other targets can differ in how they round. A result
can therefore differ by a few ulp between targets. Every target must stay inside the tolerances of
the specs.

## Release CI: how to run

Push a tag `v*`, or start the workflow by hand with
`gh workflow run release-ci.yml --ref <branch>` or from the Actions page.
`.github/workflows/release-ci.yml` runs the native tests and the C smoke test
on macOS arm64 (`macos-latest`), Windows x64 (`windows-latest`) and Linux
aarch64 (`ubuntu-24.04-arm`).

`s390x` and `riscv64gc` run in `.github/workflows/cross.yml` with cross-rs under
QEMU, on a major tag and on a start by hand. The gate on a tag is
`.github/workflows/ci.yml`.

Runner minutes of the macOS, Windows and arm runners count against the account in
a private repository. The results of release-ci.yml are added to this page by hand
after a run. This row adds no measured value.
