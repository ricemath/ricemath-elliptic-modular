// Package ellipticmodularcgo calls Rust float64 and float32 functions through cgo
// and requires target/release/libricemath_elliptic_modular_capi.a. It covers real,
// complex, combined Jacobi and reduction types. Pure Go ellipticmodular is the
// default; EisensteinE2, Theta1Prime, Theta2Prime, Theta3Prime, Theta4Prime,
// ThetaTau, WeierstrassZeta and WeierstrassSigma remain pure Go only.
//
// This package is for tests in a clone of this repository. It does not work from
// the module cache. First build the C library: run cargo build --release for the
// capi crate, as tools/gate.sh does. Then run go test -tags ricemath_capi ./cgo/...
// in the go/ folder. Without the ricemath_capi tag the package compiles empty.
package ellipticmodularcgo
