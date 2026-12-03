package ellipticmodular

import "math"

// Nome returns dimensionless q(m) = exp(-pi K(1-m)/K(m)), where m = k².
// InvalidInputError names "m" for nonfinite inputs or values outside [0,1];
// NoConvergenceError denotes AGM failure, and NoValueError denotes overflow.
func Nome[T Float](m T) (T, error) {
	if e := checkRange("m", m, 0, 1); e != nil {
		return 0, e
	}
	if m == 0 || m == 1 {
		return m, nil
	}
	if m <= 0.5 {
		kp := sqrt(1 - m)
		r := sqrt(kp)
		onePlusR := 1 + r
		lam := m / (T(2*(1+kp)) * (onePlusR * onePlusR))
		l2 := lam * lam
		l4 := l2 * l2
		poly := 150 + T(l4*1707)
		poly = 15 + T(l4*poly)
		poly = 2 + T(l4*poly)
		return value(lam * (1 + T(l4*poly)))
	}
	g1, e := agm(T(1), sqrt(1-m))
	if e != nil {
		return 0, e
	}
	g2, e := agm(T(1), sqrt(m))
	if e != nil {
		return 0, e
	}
	return value(exp(-T(math.Pi) * g1 / g2))
}

// ParameterFromNome returns dimensionless m(q) = (theta2(0,q)/theta3(0,q))^4.
// InvalidInputError names "q" for nonfinite inputs or values outside [0,1];
// NoConvergenceError denotes failure of the 60-term sums; NoValueError denotes overflow.
// The endpoints are exact: m(0)=0, and m(q)=1 for q>=0.9 after rounding.
func ParameterFromNome[T Float](q T) (T, error) {
	if e := checkRange("q", q, 0, 1); e != nil {
		return 0, e
	}
	if q == 0 {
		return 0, nil
	}
	if q >= T(0.9) {
		return 1, nil
	}
	q2 := q * q
	p := q
	t2, t3, s2, s3 := T(1), T(1), T(1), T(1)
	for range 60 {
		t3 = t3 * p
		t2 = t2 * p * q
		s2 = s2 + t2
		s3 = s3 + T(2*t3)
		if t3 < epsilon[T]()/8 {
			r := s2 / s3
			r2 := r * r
			return value(16 * q * (r2 * r2))
		}
		p = p * q2
	}
	return 0, &NoConvergenceError{Reason: "the theta-null sums of the parameter"}
}
