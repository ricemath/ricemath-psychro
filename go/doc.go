// Package psychro calculates the properties of moist air. It is a port of the
// Rust crate in the same repository.
//
// SI uses degC, Pa, kg, m and J. IP uses degF, psi, lb, ft and Btu. Relative
// humidity is a fraction, not a percentage.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// [SI] and [IP] are the two unit systems. [SI32] and [IP32] are the same
// systems in single precision. [MoistAir] and [MoistAir32] hold a full moist-air
// state. [Error] holds the details of a failed call.
//
// # Errors
//
// Each function returns a value and an error. Check the error before you use
// the value. The kinds of error are [ErrOutOfRange], [ErrInconsistentInputs],
// [ErrNoConvergence] and [ErrNonFinite]. Use errors.Is to test a kind. Use
// errors.As to read the [Error] details.
//
// # Examples
//
// See the examples of this package, for example [System.CalcFromRelHum] and
// [System.TDewPointFromRelHum]. The file README.md of the module has a complete
// program.
package psychro
