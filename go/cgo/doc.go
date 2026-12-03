// Package ellipticmodularcgo calls Rust through the C library and requires cgo
// and target/release/libricemath_elliptic_modular_capi.a. It covers the header's
// real, complex, combined Jacobi and modular reduction functions for float64
// and float32 (suffix F32), using ellipticmodular.Complex and Reduced types.
// The pure Go ellipticmodular package is the default. Its functions EisensteinE2,
// Theta1Prime, Theta2Prime, Theta3Prime, Theta4Prime, ThetaTau, WeierstrassZeta
// and WeierstrassSigma have no C entry points and remain pure Go only.
package ellipticmodularcgo
