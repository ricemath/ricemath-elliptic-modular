package ellipticmodular

import "math"

// Abs, sqrt, floor, round and scalbn have exact or correctly rounded results
// matching the Rust libm operations (including float32 rounding). The remaining
// math wrappers use Go algorithms rather than Rust libm; float32 arguments are
// evaluated in float64 and rounded back. FMA is fused in float64 before conversion
// and can double-round for float32. Agreement is within fixture tolerances,
// rather than a promise of identical transcendental bits.
func is32[T Float]() bool { return T(1+0x1p-24) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func sinh[T Float](x T) T        { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T        { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T        { return T(math.Tanh(float64(x))) }
func asin[T Float](x T) T        { return T(math.Asin(float64(x))) }
func atan[T Float](x T) T        { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T    { return T(math.Atan2(float64(x), float64(y))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func round[T Float](x T) T       { return T(math.Round(float64(x))) }

//nolint:revive // Keep the Rust Float method name specified for this helper.
func mul_add[T Float](x, a, b T) T   { return T(math.FMA(float64(x), float64(a), float64(b))) }
func scalbn[T Float](x T, n int32) T { return T(math.Ldexp(float64(x), int(n))) }

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func checkFiniteC[T Float](name string, z Complex[T]) error {
	if z.IsFinite() {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "both parts must be finite"}
}

func checkRange[T Float](name string, v, lo, hi T) error {
	if v >= lo && v <= hi {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "outside the domain of the function"}
}
