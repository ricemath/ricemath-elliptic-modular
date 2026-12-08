// Package ellipticmodular ports the Rust crate ricemath-elliptic-modular in this
// repository: complete elliptic integrals, nomes, Jacobi elliptic and theta
// functions, modular reduction, Dedekind eta, Eisenstein series, the modular
// discriminant, and the Klein j-invariant, for float32 and float64.
// Elliptic functions use the parameter m = k². Arguments and amplitudes are in
// radians; theta uses q = exp(iπtau), modular series use q = exp(2πi tau).
package ellipticmodular

// Version is the version shared with the Rust crate.
const Version = "0.1.1"

// Float is a floating-point type supported by the functions.
type Float interface{ ~float32 | ~float64 }
