package ellipticmodular

import "errors"

// Sentinels identify error categories through errors.Is.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrUnsupported   = errors.New("unsupported input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError reports an input outside the function's domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// UnsupportedError reports valid input beyond the implemented range.
type UnsupportedError struct{ Name, Reason string }

func (e *UnsupportedError) Error() string { return "unsupported input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrUnsupported.
func (e *UnsupportedError) Is(target error) bool { return target == ErrUnsupported }

// NoValueError reports a pole or a result outside the finite range.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError reports an iteration that exceeded its limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
