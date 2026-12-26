# Methods of the uncertain forms (src/uncertain.rs)

`src/uncertain.rs` has no public function at the top level or in an `impl` block that the register tool counts. Its public functions are made by the macros `scalar_u!` and `calc_u!` and are put into `si`, `ip`, `si32` and `ip32` by `define_u_functions!`. Each is the `_u` form (one `Measured` for each input) or the `_propagate` form (arrays and an optional correlation matrix) of a plain function, and it is listed in the register as `same-as` that plain function.

## the _u and _propagate forms

**Calculates:** the value of the plain function with its standard deviation.

**Equation:** the value is the value of the plain function (the same bits). The variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with g the exact partial derivatives, u the standard deviations and r the correlation matrix (the identity when none is given). A standard deviation of 0 is an exact input.

**Steps in the code:** call the plain function for the value; widen the inputs to f64; `analyze` the nominal point with forward-mode derivatives written beside the formulas of `src/system.rs` (no finite differences); near a seam (a place where the formula changes, within 2 standard deviations) calculate the step s of the output across the seam; a corner (s <= 0.01 u) returns u + s with the `near_limit` warning; a jump makes that output unavailable with a reason. The `f32` forms calculate in f64 and round once.

**Range and errors:** the error of the plain function (`UncertainError::Plain`), a bad standard deviation, a bad correlation matrix, or no output left.

**Source:** derived in this repository (first-order propagation). The functions `mix_streams_u` and `coil_loads_u` of `src/process.rs` do not use this module's derivatives: they use central differences of the plain function (step 1e-6 of the input, at least 1e-8).
