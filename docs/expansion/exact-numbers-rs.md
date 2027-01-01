# Exact numbers in Rust

The owner rule of 2026-12-24 keeps an exact number exact until it is rounded
once to the float type. Exact numbers include integers, fractions of integers
in formulas, numbers defined by a standard, and mathematical constants such as
pi and ln 10. Measured, fitted and chosen numbers are treated separately.

The arithmetic rule has these parts:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, rather than `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt`
  for `1/3`, and `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or write
  one constant with 17 significant digits and its exact formula in a comment.
  A number defined by a standard has all its digits. This rule does not grant
  permission to read a paid standard; the repository source rules still apply.
- f. Write a power of ten as `1eN`, with `N >= 0`. Divide instead of using a
  negative power of ten: `x / 1e7`.
- g. Write a measured, fitted or chosen number as the source prints it and mark
  it `cited`, with the citation from its documentation.

## Checker and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regression cases, then `python3 -I tools/check_exact_numbers.py` for the scope.
The gate step `tools/gate.d/15-exact-numbers.sh` runs both commands in that order.
The tool uses only the Python standard library.

`tools/exact_scope.txt` contains one repository-relative source path per line.
Blank lines are ignored; a missing file fails the check. The scanner stops at
a standalone `#[cfg(test)]` line in code. It skips comments (including nested
block comments), strings, raw strings and character literals, while retaining
lifetimes as code. Integers, integer suffixes, radix literals, tuple indices,
ranges and integer method calls are not decimal float literals.

A decimal literal passes without a mark if its exact decimal value, reduced
as a fraction, has an integer or power-of-two denominator. This includes
`2.0`, `0.125` and `1e3`. Underscores and float suffixes do not affect its value.
The check uses integer arithmetic, never a conversion through a binary float.
Other decimal literals need one of these actual line-comment marks:

- `// cited: <source>` allows measured, fitted or chosen values on that line.
- `// cited-begin: <source>` through `// cited-end` allows those values in a block.
- `// exact-ok: <reason>` allows a tolerance or an algorithm limit on that line,
  never a formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` allows only a table of
  mathematical constants under part e. The reason gives the exact formula or
  the generator.

The mark must start the comment after whitespace. For example,
`// note: cited: x` does not grant an exemption. An empty source or reason fails,
even if there is no decimal literal on the line. Marks inside strings or block
comments do not grant exemptions. The author and reviewer must enforce the
meaning of a source or reason; the scanner checks syntax and decimal values,
not the scientific validity of a citation or the arithmetic transformations
in parts b through f.

An unmarked inexact literal produces exit status 1 and a diagnostic such as
`file.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`.

## Initial scope

The initial scope has **12 handwritten Rust files**, selected from tracked
`src/**/*.rs` files that pass unchanged. The six files under `src/generated/`
are excluded as generated code. No other tracked Rust source has a first
comment identifying it as tool-written. A task that adds a source file with
new functions must add its path to the scope.

The following nine handwritten files are outside the initial scope. The
counts were obtained by running this checker on their code before the test
attribute; they total **152 refused literals**. These existing literals and
all library source files remain unchanged by this task. Future work can
address them with the required source and numerical validation.

| Source file | Refused literals |
| --- | ---: |
| `src/comfort.rs` | 54 |
| `src/ip.rs` | 2 |
| `src/numeric_slope.rs` | 4 |
| `src/process.rs` | 3 |
| `src/si.rs` | 2 |
| `src/simd/aarch64.rs` | 8 |
| `src/simd/x86_64.rs` | 8 |
| `src/system.rs` | 67 |
| `src/uncertain.rs` | 4 |
