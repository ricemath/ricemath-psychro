package psychro

import "fmt"

// ErrorKind describes why a calculation failed.
type ErrorKind int

// Kinds of invalid input and solver failure.
const (
	OutOfRange         ErrorKind = iota // An input lies outside its valid range.
	InconsistentInputs                  // Valid inputs conflict with each other.
	NoConvergence                       // A solver exhausted its iterations.
	NonFinite                           // An input is NaN or infinite.
)

func (k ErrorKind) String() string {
	names := [...]string{"out_of_range", "inconsistent_inputs", "no_convergence", "non_finite"}
	if k >= OutOfRange && k <= NonFinite {
		return names[k]
	}
	return fmt.Sprintf("ErrorKind(%d)", int(k))
}

// Error identifies the failure kind and the input responsible for it.
type Error struct {
	Kind  ErrorKind
	Input string
}

// Sentinels match calculation errors by kind through errors.Is.
var (
	ErrOutOfRange         = &Error{Kind: OutOfRange}
	ErrInconsistentInputs = &Error{Kind: InconsistentInputs}
	ErrNoConvergence      = &Error{Kind: NoConvergence}
	ErrNonFinite          = &Error{Kind: NonFinite}
)

func (e *Error) Error() string {
	texts := [...]string{
		"is out of range", "is inconsistent with the other inputs",
		"did not give a converged solution", "is not a finite number",
	}
	what := "has an unknown error kind"
	if e.Kind >= OutOfRange && e.Kind <= NonFinite {
		what = texts[e.Kind]
	}
	return fmt.Sprintf("input `%s` %s", e.Input, what)
}

// Is reports whether target is the sentinel for this error's kind.
func (e *Error) Is(target error) bool {
	sentinels := [...]error{ErrOutOfRange, ErrInconsistentInputs, ErrNoConvergence, ErrNonFinite}
	return e.Kind >= OutOfRange && e.Kind <= NonFinite && target == sentinels[e.Kind]
}
