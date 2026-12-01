package psychro

import "fmt"

// ErrorKind describes why a calculation failed.
type ErrorKind int

const (
	OutOfRange         ErrorKind = iota // An input lies outside its valid range.
	InconsistentInputs                  // Valid inputs conflict with each other.
	NoConvergence                       // A solver exhausted its iterations.
	NonFinite                           // An input is NaN or infinite.
)

func (k ErrorKind) String() string {
	switch k {
	case OutOfRange:
		return "out_of_range"
	case InconsistentInputs:
		return "inconsistent_inputs"
	case NoConvergence:
		return "no_convergence"
	case NonFinite:
		return "non_finite"
	default:
		return fmt.Sprintf("ErrorKind(%d)", int(k))
	}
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
	var what string
	switch e.Kind {
	case OutOfRange:
		what = "is out of range"
	case InconsistentInputs:
		what = "is inconsistent with the other inputs"
	case NoConvergence:
		what = "did not give a converged solution"
	case NonFinite:
		what = "is not a finite number"
	default:
		what = "has an unknown error kind"
	}
	return fmt.Sprintf("input `%s` %s", e.Input, what)
}

// Is reports whether target is the sentinel for this error's kind.
func (e *Error) Is(target error) bool {
	switch e.Kind {
	case OutOfRange:
		return target == ErrOutOfRange
	case InconsistentInputs:
		return target == ErrInconsistentInputs
	case NoConvergence:
		return target == ErrNoConvergence
	case NonFinite:
		return target == ErrNonFinite
	default:
		return false
	}
}
