# Methods of the error type (src/error.rs)

## Error accessors

`Error::kind` returns the stored `ErrorKind`. `Error::input` returns the stored name of the
input (a `&'static str`) that caused the error. Both are `const`, take `&self`, copy a field
and cannot fail. The type has no other public function; `Error::new` is crate-private.
They are definitions (plain accessors); no outside source.

## ErrorKind::as_str

**Calculates:** the fixed name of an error kind. The code is one `match`:
`OutOfRange` gives `"out_of_range"`, `InconsistentInputs` gives `"inconsistent_inputs"`,
`NoConvergence` gives `"no_convergence"`, `NonFinite` gives `"non_finite"`. The `Display` form
of the kind writes the same text. It cannot fail. A definition; no outside source.
