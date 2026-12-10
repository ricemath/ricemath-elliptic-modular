// Package ellipticmodular ports the Rust crate ricemath-elliptic-modular of
// this repository. It calculates complete, incomplete and Carlson elliptic
// integrals, nomes, Jacobi elliptic functions, theta functions, modular
// reduction, the Dedekind eta function, Eisenstein series, the modular
// discriminant, the Klein j-invariant and Weierstrass functions, for float32
// and float64.
//
// The package is pure Go. It uses the standard library only and needs no cgo.
//
// # Conventions
//
// Elliptic functions use the parameter m = k², not the modulus k. Arguments
// and amplitudes are in radians. Theta functions of a nome use
// q = exp(iπτ). Modular series use q = exp(2πiτ).
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Generic functions use
// T [Float]. [Complex] holds the fields Re and Im. [Reduced] holds the result
// of [ReduceTau].
//
// # Errors
//
// A function that can fail returns a value and an error. A successful call
// returns a nil error. Test the category with errors.Is and one of
// [ErrInvalidInput], [ErrUnsupported], [ErrNoValue] or [ErrNoConvergence].
// Read the details with errors.As and one of [InvalidInputError],
// [UnsupportedError], [NoValueError] or [NoConvergenceError].
//
// # Examples
//
// See the examples in example_test.go, for example [Ellipk] and [Nome].
// The guide https://github.com/ricemath/ricemath-elliptic-modular/blob/HEAD/docs/go.md
// lists every function.
package ellipticmodular
