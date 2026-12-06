package ellipticmodular

import "math"

func eisensteinSeries[T Float](q Complex[T], k int, c float64) (Complex[T], error) {
	sum, qn, an := ComplexOne[T](), ComplexOne[T](), T(1)
	aq := q.Abs()
	for n := uint64(1); n <= 64; n++ {
		qn = qn.Mul(q)
		an *= aq
		sigma := uint64(0)
		for d := uint64(1); d <= n; d++ {
			if n%d == 0 {
				power := uint64(1)
				for range k - 1 {
					power *= d
				}
				sigma += power
			}
		}
		sum = sum.Add(qn.Scale(T(c) * T(sigma)))
		nt, nk := T(n), T(1)
		for range k {
			nk *= nt
		}
		if T(an*nk)*1024 <= epsilon[T]() {
			return sum, nil
		}
	}
	return Complex[T]{}, &NoConvergenceError{Reason: "the Eisenstein series at the reduced point"}
}

func discriminantProduct[T Float](q Complex[T]) (Complex[T], error) {
	p, qn := ComplexOne[T](), ComplexOne[T]()
	for range 64 {
		qn = qn.Mul(q)
		p = p.Mul(ComplexOne[T]().Sub(qn))
		if qn.Abs() <= epsilon[T]()/64 {
			p2 := p.Mul(p)
			p4 := p2.Mul(p2)
			p8 := p4.Mul(p4)
			p16 := p8.Mul(p8)
			return q.Mul(p16.Mul(p8)), nil
		}
	}
	return Complex[T]{}, &NoConvergenceError{Reason: "the discriminant product at the reduced point"}
}

// EisensteinE4 returns dimensionless E4 = 1 + 240 sum sigma_3(n) q^n, q=exp(2 pi i tau).
// Finite dimensionless tau must have Im tau > 0. Errors: InvalidInput or Unsupported
// named tau, NoConvergence on reduction/series exhaustion, NoValue on nonfinite results.
func EisensteinE4[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	s := r.AutomorphyFactor(tau)
	s2 := s.Mul(s)
	s4 := s2.Mul(s2)
	e, err := eisensteinSeries(nome(r.Tau), 4, 240)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e.Div(s4))
}

// EisensteinE6 returns dimensionless E6 = 1 - 504 sum sigma_5(n) q^n, q=exp(2 pi i tau).
// Finite dimensionless tau must have Im tau > 0. Errors: InvalidInput or Unsupported
// named tau, NoConvergence on reduction/series exhaustion, NoValue on nonfinite results.
func EisensteinE6[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	s := r.AutomorphyFactor(tau)
	s2 := s.Mul(s)
	e, err := eisensteinSeries(nome(r.Tau), 6, -504)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e.Div(s2.Mul(s2).Mul(s2)))
}

// ModularDiscriminant returns dimensionless Delta = q prod(1-q^n)^24, q=exp(2 pi i tau).
// Finite dimensionless tau must have Im tau > 0. Errors: InvalidInput or Unsupported
// named tau, NoConvergence on reduction/product exhaustion, NoValue on nonfinite results.
func ModularDiscriminant[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	s := r.AutomorphyFactor(tau)
	s2 := s.Mul(s)
	s4 := s2.Mul(s2)
	d, err := discriminantProduct(nome(r.Tau))
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(d.Div(s4.Mul(s4).Mul(s4)))
}

// KleinJ returns dimensionless j = E4^3/Delta, normalized by j(i)=1728.
// Finite dimensionless tau must have Im tau > 0. Errors: InvalidInput or Unsupported
// named tau, NoConvergence on reduction/series/product exhaustion, NoValue on nonfinite results.
func KleinJ[T Float](tau Complex[T]) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	q := nome(r.Tau)
	e4, err := eisensteinSeries(q, 4, 240)
	if err != nil {
		return Complex[T]{}, err
	}
	d, err := discriminantProduct(q)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e4.Mul(e4).Mul(e4).Div(d))
}

// WeierstrassG2 returns g2 = (4 pi^4/3) E4 for the lattice Z + Z tau (period unit 1).
// It has inverse fourth-power lattice units. Errors are those of EisensteinE4,
// including InvalidInput/Unsupported named tau, and NoValue on overflow.
func WeierstrassG2[T Float](tau Complex[T]) (Complex[T], error) {
	pi := T(math.Pi)
	pi2 := pi * pi
	e, err := EisensteinE4(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e.Scale(T(T(4*pi2)*pi2) / 3))
}

// WeierstrassG3 returns g3 = (8 pi^6/27) E6 for the lattice Z + Z tau (period unit 1).
// It has inverse sixth-power lattice units. Errors are those of EisensteinE6,
// including InvalidInput/Unsupported named tau, and NoValue on overflow.
func WeierstrassG3[T Float](tau Complex[T]) (Complex[T], error) {
	pi := T(math.Pi)
	pi2 := pi * pi
	e, err := EisensteinE6(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e.Scale(T(T(T(8*pi2)*pi2)*pi2) / 27))
}

func convertComplex[A, B Float](z Complex[A]) Complex[B] { return NewComplex(B(z.Re), B(z.Im)) }
func latticePoint[T Float](z, tau Complex[T]) bool {
	n := round(z.Im / tau.Im)
	x := mulAdd(-n, tau.Re, z.Re)
	return mulAdd(-n, tau.Im, z.Im) == 0 && x == round(x)
}

func weierstrass[T Float](z, tau Complex[T], derivative bool) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	if inputErr := checkFiniteC("z", z); inputErr != nil {
		return Complex[T]{}, inputErr
	}
	if is32[T]() {
		v, e := weierstrass(convertComplex[T, float64](z), convertComplex[T, float64](tau), derivative)
		if e != nil {
			return Complex[T]{}, e
		}
		return valueC(convertComplex[float64, T](v))
	}
	s := r.AutomorphyFactor(tau)
	w, err := valueC(z.Div(s))
	if err != nil {
		return Complex[T]{}, err
	}
	w = w.Sub(r.Tau.Scale(round(w.Im / r.Tau.Im)))
	w.Re -= round(w.Re)
	pi := T(math.Pi)
	q := NewComplex(-T(pi*r.Tau.Im), T(pi*r.Tau.Re)).Exp()
	v := w.Scale(pi)
	a, err := Theta1(v, q)
	if err != nil {
		return Complex[T]{}, err
	}
	if a == ComplexZero[T]() || latticePoint(z, tau) {
		return Complex[T]{}, &NoValueError{Reason: "a pole of the Weierstrass function"}
	}
	return weierstrassQuotient(v, q, a, s, derivative)
}

func weierstrassQuotient[T Float](v, q, a, s Complex[T], derivative bool) (Complex[T], error) {
	t2, err := Theta2(ComplexZero[T](), q)
	if err != nil {
		return Complex[T]{}, err
	}
	t3, err := Theta3(ComplexZero[T](), q)
	if err != nil {
		return Complex[T]{}, err
	}
	d, err := Theta4(v, q)
	if err != nil {
		return Complex[T]{}, err
	}
	pi := T(math.Pi)
	pi2 := pi * pi
	s2 := s.Mul(s)
	if derivative {
		t4, e := Theta4(ComplexZero[T](), q)
		if e != nil {
			return Complex[T]{}, e
		}
		product := t2.Mul(t3).Mul(t4)
		b, e := Theta2(v, q)
		if e != nil {
			return Complex[T]{}, e
		}
		c, e := Theta3(v, q)
		if e != nil {
			return Complex[T]{}, e
		}
		return valueC(product.Mul(product).Mul(b).Mul(c).Mul(d).Div(a.Mul(a).Mul(a)).Scale(T(-2*pi2) * pi).Div(s2.Mul(s)))
	}
	ratio := t2.Mul(t3).Mul(d).Div(a)
	t22, t32 := t2.Mul(t2), t3.Mul(t3)
	return valueC(ratio.Mul(ratio).Sub(t22.Mul(t22).Add(t32.Mul(t32)).Scale(T(1) / 3)).Scale(pi2).Div(s2))
}

// WeierstrassP returns p(z;tau) = 1/z^2 + sum over nonzero lattice w of (1/(z-w)^2-1/w^2).
// Periods are 1 and tau; z uses lattice units and p inverse squared units.
// Errors: reduction/theta errors, InvalidInput named z when nonfinite, NoValue at poles or overflow.
func WeierstrassP[T Float](z, tau Complex[T]) (Complex[T], error) { return weierstrass(z, tau, false) }

// WeierstrassPPrime returns d p(z;tau)/dz, in inverse cubed lattice units, for periods 1 and tau.
// Errors: reduction/theta errors, InvalidInput named z when nonfinite, NoValue at poles or overflow.
func WeierstrassPPrime[T Float](z, tau Complex[T]) (Complex[T], error) {
	return weierstrass(z, tau, true)
}

func weierstrassZetaSigma[T Float](z, tau Complex[T], sigma bool) (Complex[T], error) {
	r, err := ReduceTau(tau)
	if err != nil {
		return Complex[T]{}, err
	}
	if inputErr := checkFiniteC("z", z); inputErr != nil {
		return Complex[T]{}, inputErr
	}
	if is32[T]() {
		v, e := weierstrassZetaSigma(convertComplex[T, float64](z), convertComplex[T, float64](tau), sigma)
		if e != nil {
			return Complex[T]{}, e
		}
		return valueC(convertComplex[float64, T](v))
	}
	if latticePoint(z, tau) {
		if sigma {
			return ComplexZero[T](), nil
		}
		return Complex[T]{}, &NoValueError{Reason: "a pole of the Weierstrass zeta function"}
	}
	s := r.AutomorphyFactor(tau)
	w, err := valueC(z.Div(s))
	if err != nil {
		return Complex[T]{}, err
	}
	pi := T(math.Pi)
	q := NewComplex(-T(pi*r.Tau.Im), T(pi*r.Tau.Re)).Exp()
	e, err := EisensteinE2(r.Tau)
	if err != nil {
		return Complex[T]{}, err
	}
	e = e.Scale(T(pi*pi) / 3)
	v := w.Scale(pi)
	a, err := Theta1(v, q)
	if err != nil {
		return Complex[T]{}, err
	}
	if sigma {
		d, primeErr := Theta1Prime(ComplexZero[T](), q)
		if primeErr != nil {
			return Complex[T]{}, primeErr
		}
		return valueC(s.Mul(e.Mul(w).Mul(w).Scale(0.5).Exp()).Mul(a).Div(d.Scale(pi)))
	}
	d, err := Theta1Prime(v, q)
	if err != nil {
		return Complex[T]{}, err
	}
	return valueC(e.Mul(w).Add(d.Div(a).Scale(pi)).Div(s))
}

// WeierstrassZeta returns zeta = d log(sigma)/dz for periods 1 and tau, in inverse lattice units.
// Errors: reduction/theta errors, InvalidInput named z when nonfinite, NoValue at lattice poles or overflow.
func WeierstrassZeta[T Float](z, tau Complex[T]) (Complex[T], error) {
	return weierstrassZetaSigma(z, tau, false)
}

// WeierstrassSigma returns sigma(z) = z prod over nonzero lattice w of
// (1-z/w) exp(z/w + z^2/(2w^2)), normalized by sigma(z) ~ z.
// The periods are 1 and tau; z and sigma have lattice units.
// Errors: reduction/theta errors, InvalidInput named z when nonfinite, NoValue on overflow; lattice points are zeros.
func WeierstrassSigma[T Float](z, tau Complex[T]) (Complex[T], error) {
	return weierstrassZetaSigma(z, tau, true)
}
