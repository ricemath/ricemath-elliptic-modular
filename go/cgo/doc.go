// Package ellipticmodularcgo calls Rust float64 and float32 functions through cgo
// and requires target/release/libricemath_elliptic_modular_capi.a. It covers real,
// complex, combined Jacobi and reduction types. Pure Go ellipticmodular is the
// default; EisensteinE2, Theta1Prime, Theta2Prime, Theta3Prime, Theta4Prime,
// ThetaTau, WeierstrassZeta and WeierstrassSigma remain pure Go only.
package ellipticmodularcgo
