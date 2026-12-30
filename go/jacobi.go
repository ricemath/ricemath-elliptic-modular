package ellipticmodular

// jacobiValues uses the descending Landen transformation with fixed storage.
// The explicit T conversions prevent product/sum fusion across Rust operations.
func jacobiValues[T Float](u, m T) (sn, cn, dn, am T, err error) {
	if err = checkFinite("m", m); err != nil {
		return
	}
	if err = checkRange("m", m, 0, 1); err != nil {
		return
	}
	if err = checkFinite("u", u); err != nil {
		return
	}
	if m == 1 {
		am = atan(sinh(u))
		cn = 1 / cosh(u)
		return sin(am), cn, cn, am, nil
	}
	m1 := 1 - m
	var a, c [30]T
	a[0], c[0] = 1, sqrt(m)
	b, n := sqrt(m1), 0
	for abs(c[n]) > epsilon[T]()*a[n] {
		n++
		if n == len(a) {
			return 0, 0, 0, 0, &NoConvergenceError{Reason: "the descending Landen transformation"}
		}
		an := (a[n-1] + b) * 0.5
		c[n] = (c[n-1] * c[n-1]) / (4 * an)
		b = sqrt(a[n-1] * b)
		a[n] = an
	}
	phi := scalbn(u*a[n], int32(n))
	if !isFinite(phi) {
		return 0, 0, 0, 0, &NoValueError{Reason: "the amplitude is above the largest value of the type"}
	}
	for j := n; j >= 1; j-- {
		phi = (phi + asin(c[j]/a[j]*sin(phi))) * 0.5
	}
	sn, cn = sin(phi), cos(phi)
	dn = sqrt(m1 + T(m*cn*cn))
	return sn, cn, dn, phi, nil
}

// JacobiSnCnDn returns dimensionless sn(u|m), cn(u|m), dn(u|m), where
// sn=sin(am), cn=cos(am), dn=sqrt(1-m+m*cn²). The argument u is dimensionless.
// InvalidInputError checks finite m in [0,1] before finite u;
// NoConvergenceError denotes failure of the Landen iteration within 30 steps.
func JacobiSnCnDn[T Float](u, m T) (sn, cn, dn T, err error) {
	s, c, d, _, e := jacobiValues(u, m)
	return s, c, d, e
}

// JacobiSn returns sn(u|m)=sin(am(u|m)), dimensionless, for dimensionless u.
// InvalidInputError checks finite m in [0,1] before finite u;
// NoConvergenceError denotes Landen iteration failure.
func JacobiSn[T Float](u, m T) (T, error) {
	s, _, _, _, e := jacobiValues(u, m)
	return s, e
}

// JacobiCn returns cn(u|m)=cos(am(u|m)), dimensionless, for dimensionless u.
// InvalidInputError checks finite m in [0,1] before finite u;
// NoConvergenceError denotes Landen iteration failure.
func JacobiCn[T Float](u, m T) (T, error) {
	_, c, _, _, e := jacobiValues(u, m)
	return c, e
}

// JacobiDn returns dn(u|m)=sqrt(1-m+m*cn(u|m)²), dimensionless.
// The argument u is dimensionless. InvalidInputError checks finite m in [0,1]
// before finite u; NoConvergenceError denotes Landen iteration failure.
func JacobiDn[T Float](u, m T) (T, error) {
	_, _, d, _, e := jacobiValues(u, m)
	return d, e
}

// JacobiSnCnDnAnyM returns dimensionless (sn,cn,dn)(u|m) for dimensionless u.
// For m>1 it returns (s/sqrt(m),d,c) at (u*sqrt(m),1/m); for m<0 it
// returns (s/(d*sqrt(1-m)),c/d,1/d) at (u*sqrt(1-m),-m/(1-m)).
// InvalidInputError checks finite m before finite u, including transformed u;
// NoConvergenceError denotes Landen iteration failure.
func JacobiSnCnDnAnyM[T Float](u, m T) (sn, cn, dn T, err error) {
	if e := checkFinite("m", m); e != nil {
		return 0, 0, 0, e
	}
	if e := checkFinite("u", u); e != nil {
		return 0, 0, 0, e
	}
	if m > 1 {
		r := sqrt(m)
		s, c, d, e := JacobiSnCnDn(u*r, 1/m)
		if e != nil {
			return 0, 0, 0, e
		}
		return finite3(s/r, d, c)
	}
	if m < 0 {
		n := 1 - m
		r := sqrt(n)
		s, c, d, e := JacobiSnCnDn(u*r, -m/n)
		if e != nil {
			return 0, 0, 0, e
		}
		return finite3(s/(d*r), c/d, 1/d)
	}
	return JacobiSnCnDn(u, m)
}

// JacobiSnAnyM returns dimensionless sn(u|m)=sin(am(u|m)) for dimensionless u
// and every finite m, using JacobiSnCnDnAnyM's transformations.
// InvalidInputError checks m before u; NoConvergenceError denotes iteration failure.
func JacobiSnAnyM[T Float](u, m T) (T, error) {
	s, _, _, e := JacobiSnCnDnAnyM(u, m)
	return s, e
}

// JacobiCnAnyM returns dimensionless cn(u|m) for dimensionless u and every
// finite m, using JacobiSnCnDnAnyM's transformations and sn²+cn²=1.
// InvalidInputError checks m before u; NoConvergenceError denotes iteration failure.
func JacobiCnAnyM[T Float](u, m T) (T, error) {
	_, c, _, e := JacobiSnCnDnAnyM(u, m)
	return c, e
}

// JacobiDnAnyM returns dimensionless dn(u|m) for dimensionless u and every
// finite m, using JacobiSnCnDnAnyM's transformations and dn²+m*sn²=1.
// InvalidInputError checks m before u; NoConvergenceError denotes iteration failure.
func JacobiDnAnyM[T Float](u, m T) (T, error) {
	_, _, d, e := JacobiSnCnDnAnyM(u, m)
	return d, e
}

// JacobiAm returns am(u|m) in radians, with sin(am)=sn and am(u+2K)=am(u)+pi
// for m<1; am(u|1)=atan(sinh(u)). The argument u is dimensionless.
// InvalidInputError checks finite m in [0,1] before finite u;
// NoConvergenceError denotes Landen iteration failure.
func JacobiAm[T Float](u, m T) (T, error) {
	_, _, _, a, e := jacobiValues(u, m)
	return a, e
}

func checkJacobiInverse[T Float](x, m T) error {
	if e := checkFinite("x", x); e != nil {
		return e
	}
	if e := checkFinite("m", m); e != nil {
		return e
	}
	return checkRange("m", m, 0, 1)
}

// JacobiArcsn returns F(asin(x)|m) in [-K,K], dimensionless, for dimensionless x.
// InvalidInputError checks finite x in [-1,1] before finite m in [0,1];
// NoValueError denotes an m=1 singularity or overflow;
// NoConvergenceError denotes integral iteration failure.
func JacobiArcsn[T Float](x, m T) (T, error) {
	if e := checkFinite("x", x); e != nil {
		return 0, e
	}
	if e := checkRange("x", x, -1, 1); e != nil {
		return 0, e
	}
	if e := checkJacobiInverse(x, m); e != nil {
		return 0, e
	}
	return Ellipf(asin(x), m)
}

// JacobiArccn returns F(acos(x)|m) in [0,2K], dimensionless, for dimensionless x.
// InvalidInputError checks finite x in [-1,1] before finite m in [0,1];
// NoValueError denotes an m=1 singularity or overflow;
// NoConvergenceError denotes integral iteration failure.
func JacobiArccn[T Float](x, m T) (T, error) {
	if e := checkFinite("x", x); e != nil {
		return 0, e
	}
	if e := checkRange("x", x, -1, 1); e != nil {
		return 0, e
	}
	if e := checkJacobiInverse(x, m); e != nil {
		return 0, e
	}
	phi := atan2(sqrt((1-x)*(1+x)), x)
	return Ellipf(phi, m)
}

// JacobiArcdn returns F(asin(sqrt((1-x)*(1+x)/m))|m) in [0,K], dimensionless.
// InvalidInputError checks finite x, finite m in (0,1], then x in [sqrt(1-m),1];
// NoValueError denotes an m=1 singularity or overflow;
// NoConvergenceError denotes integral iteration failure. The input x is dimensionless.
func JacobiArcdn[T Float](x, m T) (T, error) {
	if e := checkJacobiInverse(x, m); e != nil {
		return 0, e
	}
	if m <= 0 {
		return 0, &InvalidInputError{Name: "m", Reason: "m must be greater than 0"}
	}
	if e := checkRange("x", x, sqrt(1-m), 1); e != nil {
		return 0, e
	}
	s := fmin(sqrt((1-x)*(1+x)/m), 1)
	return Ellipf(asin(s), m)
}

// JacobiEpsilon returns epsilon(u|m)=E(am(u|m)|m), dimensionless, for dimensionless u.
// InvalidInputError checks finite m in [0,1] before finite u; NoValueError
// denotes integral overflow; NoConvergenceError denotes iteration failure.
func JacobiEpsilon[T Float](u, m T) (T, error) {
	a, e := JacobiAm(u, m)
	if e != nil {
		return 0, e
	}
	return EllipeIncomplete(a, m)
}

// JacobiZeta returns epsilon(u|m)-u*E(m)/K(m), dimensionless, for dimensionless u;
// at m=1 it returns epsilon(u|1). InvalidInputError checks finite m in [0,1]
// before finite u; NoValueError denotes integral overflow;
// NoConvergenceError denotes iteration failure.
func JacobiZeta[T Float](u, m T) (T, error) {
	ep, e := JacobiEpsilon(u, m)
	if e != nil {
		return 0, e
	}
	if m == 1 {
		return ep, nil
	}
	em, e := Ellipe(m)
	if e != nil {
		return 0, e
	}
	k, e := Ellipk(m)
	if e != nil {
		return 0, e
	}
	ratio := em / k
	return ep - T(u*ratio), nil
}

// finite3 returns the three values, or NoValueError when one is not finite.
func finite3[T Float](a, b, c T) (T, T, T, error) {
	if !isFinite(a) || !isFinite(b) || !isFinite(c) {
		return 0, 0, 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return a, b, c, nil
}
