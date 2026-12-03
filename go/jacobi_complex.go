package ellipticmodular

// valueC returns z, or NoValueError when a part of z is not finite.
func valueC[T Float](z Complex[T]) (Complex[T], error) {
	if !z.IsFinite() {
		return Complex[T]{}, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return z, nil
}

// JacobiSnCnDnComplex returns the dimensionless values (sn, cn, dn)(z|m) by the
// addition formulas. With (s,c,d) at (Re z|m) and (s1,c1,d1) at (Im z|1-m), and
// den = c1² + m s² s1²: sn = (s d1 + i c d s1 c1)/den, cn = (c c1 - i s d s1 d1)/den,
// dn = (d c1 d1 - i m s c s1)/den. Each part is divided by den on its own.
// The argument z is dimensionless; the parameter m = k² is in [0, 1].
// Errors: InvalidInputError "m" (not finite or outside [0, 1], checked first);
// InvalidInputError "z" (a part is not finite); NoValueError (den is zero, a pole,
// or a result part is not finite); NoConvergenceError (a real Landen iteration
// reaches its 30-entry limit).
func JacobiSnCnDnComplex[T Float](z Complex[T], m T) (sn, cn, dn Complex[T], err error) {
	if err = checkFinite("m", m); err != nil {
		return
	}
	if err = checkRange("m", m, 0, 1); err != nil {
		return
	}
	if err = checkFiniteC("z", z); err != nil {
		return
	}
	s, c, d, _, err := jacobiValues(z.Re, m)
	if err != nil {
		return
	}
	s1, c1, d1, _, err := jacobiValues(z.Im, 1-m)
	if err != nil {
		return
	}
	den := T(c1*c1) + T(T(m*T(s*s))*T(s1*s1))
	if den == 0 {
		err = &NoValueError{Reason: "a pole of the complex Jacobi functions"}
		return
	}
	parts := [3]Complex[T]{
		NewComplex(s*d1/den, c*d*s1*c1/den),
		NewComplex(c*c1/den, -(s*d*s1*d1)/den),
		NewComplex(d*c1*d1/den, -(m*s*c*s1)/den),
	}
	for i := range parts {
		if parts[i], err = valueC(parts[i]); err != nil {
			return
		}
	}
	return parts[0], parts[1], parts[2], nil
}

// JacobiSnComplex returns dimensionless sn(z|m) = (s d1 + i c d s1 c1)/den, with
// the factors of JacobiSnCnDnComplex. Errors: InvalidInputError "m" (checked
// first), InvalidInputError "z", NoValueError (pole or nonfinite), NoConvergenceError.
func JacobiSnComplex[T Float](z Complex[T], m T) (Complex[T], error) {
	sn, _, _, err := JacobiSnCnDnComplex(z, m)
	return sn, err
}

// JacobiCnComplex returns dimensionless cn(z|m) = (c c1 - i s d s1 d1)/den, with
// the factors of JacobiSnCnDnComplex. Errors: InvalidInputError "m" (checked
// first), InvalidInputError "z", NoValueError (pole or nonfinite), NoConvergenceError.
func JacobiCnComplex[T Float](z Complex[T], m T) (Complex[T], error) {
	_, cn, _, err := JacobiSnCnDnComplex(z, m)
	return cn, err
}

// JacobiDnComplex returns dimensionless dn(z|m) = (d c1 d1 - i m s c s1)/den, with
// the factors of JacobiSnCnDnComplex. Errors: InvalidInputError "m" (checked
// first), InvalidInputError "z", NoValueError (pole or nonfinite), NoConvergenceError.
func JacobiDnComplex[T Float](z Complex[T], m T) (Complex[T], error) {
	_, _, dn, err := JacobiSnCnDnComplex(z, m)
	return dn, err
}
