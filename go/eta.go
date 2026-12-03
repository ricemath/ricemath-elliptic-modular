package ellipticmodular

import "math"

// nome returns q = exp(2 pi i tau) of the reduced point tp.
func nome[T Float](tp Complex[T]) Complex[T] {
	twoPi := 2 * T(math.Pi)
	return NewComplex(-(twoPi * tp.Im), twoPi*tp.Re).Exp()
}

// DedekindEta returns eta(tau) = exp(pi i tau/12) prod (1 - exp(2 pi i n tau)) for the
// dimensionless tau with Im tau > 0. The product runs at the reduced point, and the
// value is transformed back with the root of unity and the principal sqrt(C tau + D).
// Errors: InvalidInputError "tau" (a part is not finite, or Im tau <= 0);
// UnsupportedError "tau" (a reduction matrix entry reaches 2^24 or 2^53);
// NoConvergenceError (reduction exceeds 1000 steps, or |q^n| > eps/64 after 64 factors);
// NoValueError (a nonfinite result).
func DedekindEta[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	tp, s, q := r.Tau, r.AutomorphyFactor(tau), nome(r.Tau)
	p, qn, stopped := ComplexOne[T](), ComplexOne[T](), false
	for range 64 {
		qn = qn.Mul(q)
		p = p.Mul(ComplexOne[T]().Sub(qn))
		if qn.Abs() <= epsilon[T]()/64 {
			stopped = true
			break
		}
	}
	if !stopped {
		return Complex[T]{}, &NoConvergenceError{Reason: "the Dedekind eta product"}
	}
	pi := T(math.Pi)
	pre := NewComplex(-(pi * tp.Im / 12), pi*tp.Re/12).Exp()
	root := NewComplex(0, pi*T(r.EtaRoot)/12).Exp()
	return valueC(pre.Mul(p).Div(root.Mul(s.Sqrt())))
}

// EisensteinE2 returns the quasi-modular E2(tau) = 1 - 24 sum n q^n/(1 - q^n), q = exp(2 pi i tau),
// for the dimensionless tau with Im tau > 0. It sums at the reduced point and adds the
// weight-two correction 6 i C/pi (C tau + D), then divides by (C tau + D)².
// Errors: InvalidInputError "tau" (a part is not finite, or Im tau <= 0);
// UnsupportedError "tau" (a reduction matrix entry reaches 2^24 or 2^53);
// NoConvergenceError (reduction fails, or n|q^n| > eps/64 after 64 terms);
// NoValueError (a nonfinite result).
func EisensteinE2[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	s := r.AutomorphyFactor(tau)
	c := r.AutomorphyFactor(NewComplex[T](0, 1)).Im
	q := nome(r.Tau)
	e, qn := ComplexOne[T](), ComplexOne[T]()
	for n := 1; n <= 64; n++ {
		nt := T(float64(n))
		qn = qn.Mul(q)
		e = e.Sub(qn.Scale(nt).Div(ComplexOne[T]().Sub(qn)).Scale(24))
		if T(nt*qn.Abs()) <= epsilon[T]()/64 {
			correction := NewComplex(0, T(6*c)/T(math.Pi)).Mul(s)
			return valueC(e.Add(correction).Div(s.Mul(s)))
		}
	}
	return Complex[T]{}, &NoConvergenceError{Reason: "the Eisenstein E2 series"}
}
