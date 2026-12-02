package ellipticmodular

import "math"

// Complex represents Re + i Im, with component units set by the caller.
// Arithmetic has IEEE floating-point results and returns no errors.
type Complex[T Float] struct {
	Re T // Re is the real component, in the caller's units.
	Im T // Im is the imaginary component, in the caller's units.
}

// NewComplex returns re + i im in the supplied units, without validation or errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// ComplexFromReal returns re + 0i in the supplied units; it returns no errors.
func ComplexFromReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// ComplexZero returns dimensionless 0 + 0i; it returns no errors.
func ComplexZero[T Float]() Complex[T] { return NewComplex(T(0), T(0)) }

// ComplexOne returns dimensionless 1 + 0i; it returns no errors.
func ComplexOne[T Float]() Complex[T] { return NewComplex(T(1), T(0)) }

// Conj returns Re - i Im in the input units; it returns no errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// Scale returns k*z, with units multiplied by k's units; it returns no errors.
func (z Complex[T]) Scale(k T) Complex[T] { return NewComplex(z.Re*k, z.Im*k) }

// NormSqr returns Re² + Im² in squared input units; overflow gives +Inf, no error.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in input units, avoiding squared overflow; no errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Arg returns atan2(Im, Re) in radians, preserving signed zero; no errors.
func (z Complex[T]) Arg() T { return atan2(z.Im, z.Re) }

// IsFinite reports whether Re and Im are finite, independent of units; no errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Exp returns exp(Re)*(cos(Im)+i*sin(Im)) for dimensionless z (Im in radians).
// Overflow and invalid inputs yield IEEE values, without errors.
func (z Complex[T]) Exp() Complex[T] {
	e := exp(z.Re)
	return NewComplex(e*cos(z.Im), e*sin(z.Im))
}

// Ln returns the principal ln|z| + i arg(z) for dimensionless z, phase in radians.
// The cut follows signed zero on the negative real axis; zero gives -Inf, no error.
func (z Complex[T]) Ln() Complex[T] { return NewComplex(ln(z.Abs()), z.Arg()) }

// Sqrt returns the principal square root, in square-root input units, without errors.
// Its real part is nonnegative; Im's signed zero selects the negative-real cut side.
// Intermediate overflow follows the Rust formula and can produce nonfinite values.
func (z Complex[T]) Sqrt() Complex[T] {
	if z.Re == 0 && z.Im == 0 {
		return NewComplex(T(0), z.Im)
	}
	r := z.Abs()
	if z.Re >= 0 {
		t := sqrt((r + z.Re) * T(0.5))
		return NewComplex(t, z.Im/(t+t))
	}
	t := sqrt((r - z.Re) * T(0.5))
	neg := z.Im < 0 || (z.Im == 0 && math.Signbit(float64(z.Im)))
	re := abs(z.Im) / (t + t)
	if neg {
		return NewComplex(re, -t)
	}
	return NewComplex(re, t)
}

// Add returns z+w in the shared input units; it returns no errors.
func (z Complex[T]) Add(w Complex[T]) Complex[T] { return NewComplex(z.Re+w.Re, z.Im+w.Im) }

// Sub returns z-w in the shared input units; it returns no errors.
func (z Complex[T]) Sub(w Complex[T]) Complex[T] { return NewComplex(z.Re-w.Re, z.Im-w.Im) }

// Mul returns z*w in the product of input units; it returns no errors.
func (z Complex[T]) Mul(w Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*w.Re)-T(z.Im*w.Im), T(z.Re*w.Im)+T(z.Im*w.Re))
}

// Div returns z/w by Smith's scaled division, in the quotient of input units.
// Division by zero and overflow yield IEEE values without errors.
func (z Complex[T]) Div(w Complex[T]) Complex[T] {
	if abs(w.Re) >= abs(w.Im) {
		r := w.Im / w.Re
		d := w.Re + T(w.Im*r)
		return NewComplex((z.Re+T(z.Im*r))/d, (z.Im-T(z.Re*r))/d)
	}
	r := w.Re / w.Im
	d := T(w.Re*r) + w.Im
	return NewComplex((T(z.Re*r)+z.Im)/d, (T(z.Im*r)-z.Re)/d)
}

// Neg returns -Re - i Im in the input units; it returns no errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
