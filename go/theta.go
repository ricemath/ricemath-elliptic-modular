package ellipticmodular

import "math"

func thetaCheck[T Float](z, q Complex[T]) error {
	if e := checkFiniteC("q", q); e != nil {
		return e
	}
	modulus := q.Abs()
	if modulus >= 1 {
		return &InvalidInputError{Name: "q", Reason: "modulus must be less than one"}
	}
	if e := checkFiniteC("z", z); e != nil {
		return e
	}
	if modulus > T(0.6) {
		return &UnsupportedError{Name: "q", Reason: "modulus exceeds THETA_Q_MAX"}
	}
	return nil
}

func thetaSeries[T Float](n int, l, w Complex[T], derivative bool) (Complex[T], Complex[T], error) {
	digits := 53
	if is32[T]() {
		digits = 24
	}
	bound := T(float64(digits+4) * math.Ln2)
	lam := -l.Re
	sum, prime := ComplexZero[T](), ComplexZero[T]()
	if n > 2 {
		sum = ComplexOne[T]()
	}
	for term := range 200 {
		jInt := term
		if n > 2 {
			jInt++
		}
		j := T(jInt)
		h := j
		if n <= 2 {
			h = j + 0.5
		}
		e := l.Scale(h * h)
		iw := NewComplex(T(0), 2*h).Mul(w)
		a, b := e.Add(iw).Exp(), e.Sub(iw).Exp()
		v, d := a.Add(b), a.Sub(b).Mul(NewComplex(T(0), 2*h))
		if n == 1 {
			v = a.Sub(b).Mul(NewComplex[T](0, -1))
			d = a.Add(b).Scale(2 * h)
		}
		if (n == 1 || n == 4) && jInt%2 != 0 {
			v = v.Neg()
			d = d.Neg()
		}
		prime = prime.Add(d)
		sum = sum.Add(v)
		weight := T(0)
		if derivative {
			weight = ln(1 + T(2*h))
		}
		if jInt >= 1 && lam*j*(j-1) >= bound+weight {
			return sum, prime, nil
		}
	}
	return Complex[T]{}, Complex[T]{}, &NoConvergenceError{Reason: "theta series did not converge in 200 terms"}
}

func thetaOdd[T Float](v T) bool { return v-T(2*floor(v*0.5)) != 0 }

func theta[T Float](n int, z, q Complex[T], derivative bool, logFactor *Complex[T]) (Complex[T], error) {
	if logFactor == nil {
		if e := thetaCheck(z, q); e != nil {
			return Complex[T]{}, e
		}
		if q.Abs() == 0 {
			if derivative || n <= 2 {
				return ComplexZero[T](), nil
			}
			return ComplexOne[T](), nil
		}
	}
	l := q
	if logFactor == nil {
		l = q.Ln()
	}
	lam := -l.Re
	k := round(z.Im / lam)
	w := z.Add(NewComplex(T(0), k).Mul(l))
	n1 := round(w.Re / T(math.Pi))
	w.Re = w.Re - T(n1*T(math.Pi))
	sum, prime, e := thetaSeries(n, l, w, derivative)
	if e != nil {
		return Complex[T]{}, e
	}
	factor := ComplexZero[T]()
	if logFactor != nil {
		factor = *logFactor
	}
	f := factor.Add(l.Scale(-k * k)).Sub(NewComplex(T(0), 2*k).Mul(w)).Exp()
	if derivative {
		sum = prime.Sub(NewComplex(T(0), 2*k).Mul(sum))
	}
	if ((n == 1 || n == 4) && thetaOdd(k)) != ((n == 1 || n == 2) && thetaOdd(n1)) {
		sum = sum.Neg()
	}
	return valueC(f.Mul(sum))
}

// Theta1 returns 2 q^(1/4) sum (-1)^j q^(j(j+1)) sin((2j+1)z), dimensionless, z in radians.
// The fourth root is principal. Errors: InvalidInputError (q then z), UnsupportedError (|q|>0.6),
// NoConvergenceError (200 terms), or NoValueError (nonfinite result); |q| must be <1.
func Theta1[T Float](z, q Complex[T]) (Complex[T], error) { return theta(1, z, q, false, nil) }

// Theta2 returns 2 q^(1/4) sum q^(j(j+1)) cos((2j+1)z), dimensionless, z in radians.
// The root and errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta2[T Float](z, q Complex[T]) (Complex[T], error) { return theta(2, z, q, false, nil) }

// Theta3 returns 1 + 2 sum q^(j²) cos(2jz), j>=1, dimensionless, z in radians.
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta3[T Float](z, q Complex[T]) (Complex[T], error) { return theta(3, z, q, false, nil) }

// Theta4 returns 1 + 2 sum (-1)^j q^(j²) cos(2jz), j>=1, dimensionless, z in radians.
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta4[T Float](z, q Complex[T]) (Complex[T], error) { return theta(4, z, q, false, nil) }

// Theta1Prime returns d Theta1(z,q)/dz, per radian, using the principal q^(1/4).
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta1Prime[T Float](z, q Complex[T]) (Complex[T], error) { return theta(1, z, q, true, nil) }

// Theta2Prime returns d Theta2(z,q)/dz, per radian, using the principal q^(1/4).
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta2Prime[T Float](z, q Complex[T]) (Complex[T], error) { return theta(2, z, q, true, nil) }

// Theta3Prime returns d Theta3(z,q)/dz, per radian.
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta3Prime[T Float](z, q Complex[T]) (Complex[T], error) { return theta(3, z, q, true, nil) }

// Theta4Prime returns d Theta4(z,q)/dz, per radian.
// Errors follow Theta1: InvalidInputError, UnsupportedError, NoConvergenceError, NoValueError.
func Theta4Prime[T Float](z, q Complex[T]) (Complex[T], error) { return theta(4, z, q, true, nil) }

func thetaTauShift[T Float](tau *Complex[T], orders *[4]int, factors *[4]Complex[T]) {
	shift := round(tau.Re)
	tau.Re = tau.Re - shift
	residue := shift - T(8*floor(shift/8))
	for j, order := range orders {
		if order <= 2 {
			factors[j] = factors[j].Add(NewComplex(T(0), T(T(math.Pi)*residue)/4))
		} else if thetaOdd(shift) {
			orders[j] = 7 - order
		}
	}
}

func thetaTauInvert[T Float](z, tau Complex[T], orders *[4]int, factors *[4]Complex[T]) (Complex[T], Complex[T], error) {
	i := NewComplex[T](0, 1)
	common := i.Neg().Mul(tau).Ln().Neg().Scale(0.5).Sub(i.Mul(z.Div(tau)).Mul(z.Scale(1 / T(math.Pi))))
	for j, order := range orders {
		factors[j] = factors[j].Add(common)
		if order == 1 {
			factors[j] = factors[j].Add(i.Scale(T(math.Pi / 2)))
		} else if order == 2 || order == 4 {
			orders[j] = 6 - order
		}
	}
	z = z.Div(tau)
	tau = ComplexOne[T]().Neg().Div(tau)
	finite := z.IsFinite() && tau.IsFinite()
	for _, f := range factors {
		finite = finite && f.IsFinite()
	}
	if !finite {
		return z, tau, &NoValueError{Reason: "theta transformation overflow"}
	}
	return z, tau, nil
}

// ThetaTau returns theta1 through theta4 for q=exp(i pi tau), dimensionless, z in radians.
// The continuous phase exp(i pi tau/4) is retained through modular transformations.
// Errors: InvalidInputError (nonfinite tau, Im tau<=0, then nonfinite z), NoValueError
// (overflow), UnsupportedError (64 reductions), NoConvergenceError (200 series terms).
func ThetaTau[T Float](z, tau Complex[T]) ([4]Complex[T], error) {
	var values [4]Complex[T]
	if e := checkFiniteC("tau", tau); e != nil {
		return values, e
	}
	if tau.Im <= 0 {
		return values, &InvalidInputError{Name: "tau", Reason: "imaginary part must be positive"}
	}
	if e := checkFiniteC("z", z); e != nil {
		return values, e
	}
	orders := [4]int{1, 2, 3, 4}
	var factors [4]Complex[T]
	for range 64 {
		thetaTauShift(&tau, &orders, &factors)
		if tau.Im >= T(0.17) {
			for j, order := range orders {
				v, e := theta(order, z, NewComplex[T](0, 1).Mul(tau.Scale(T(math.Pi))), false, &factors[j])
				if e != nil {
					return [4]Complex[T]{}, e
				}
				values[j] = v
			}
			return values, nil
		}
		var e error
		z, tau, e = thetaTauInvert(z, tau, &orders, &factors)
		if e != nil {
			return values, e
		}
	}
	return values, &UnsupportedError{Name: "tau", Reason: "theta reduction exceeded 64 steps"}
}
