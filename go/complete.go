package ellipticmodular

import "math"

const agmMaxSteps = 40

func maxFloat[T Float]() T {
	if is32[T]() {
		return T(math.MaxFloat32)
	}
	v := math.MaxFloat64
	return T(v)
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func agm[T Float](a, b T) (T, error) {
	for i := 0; i < agmMaxSteps; i++ {
		if abs(a-b) <= epsilon[T]()*a {
			return (a + b) * 0.5, nil
		}
		s := sqrt(a * b)
		a = (a + b) * 0.5
		b = s
	}
	return 0, &NoConvergenceError{Reason: "the arithmetic-geometric mean"}
}

func checkM[T Float](m T) error {
	if e := checkFinite("m", m); e != nil {
		return e
	}
	return checkRange("m", m, -maxFloat[T](), 1)
}

// Ellipk returns K(m) = integral_0^(pi/2) dt/sqrt(1-m*sin(t)^2), dimensionless.
// The parameter is m=k². InvalidInputError names nonfinite m or m>1;
// NoValueError denotes m=1 or overflow; NoConvergenceError denotes AGM failure.
func Ellipk[T Float](m T) (T, error) {
	if e := checkM(m); e != nil {
		return 0, e
	}
	if m == 1 {
		return 0, &NoValueError{Reason: "K(1) is infinite"}
	}
	g, e := agm(T(1), sqrt(1-m))
	if e != nil {
		return 0, e
	}
	return value(T(math.Pi/2) / g)
}

// Ellipe returns E(m) = integral_0^(pi/2) sqrt(1-m*sin(t)^2) dt, dimensionless.
// InvalidInputError names nonfinite m or m>1; NoValueError denotes overflow;
// NoConvergenceError denotes failure of the AGM within 40 steps. E(1)=1.
func Ellipe[T Float](m T) (T, error) {
	if e := checkM(m); e != nil {
		return 0, e
	}
	if m == 1 {
		return 1, nil
	}
	a, b := T(1), sqrt(1-m)
	csq, s, p := m, m*0.5, T(0.5)
	for i := 0; i < agmMaxSteps; i++ {
		a1 := (a + b) * 0.5
		c1 := csq / (4 * a1)
		b = sqrt(a * b)
		a = a1
		csq = c1 * c1
		p = p * 2
		s = s + T(p*csq)
		if abs(c1) <= epsilon[T]()*a {
			k := T(math.Pi/2) / a
			return value(k * (1 - s))
		}
	}
	return 0, &NoConvergenceError{Reason: "the arithmetic-geometric mean of E(m)"}
}

// Expand after u=A/(t+A); degree n integrates to 1/(2n+1) for RF,
// or 3/(2n+3) for RD/RJ. Six coefficients preserve the Rust truncation.
func symmetricSeries[T Float](d []T, rd bool) T {
	p := [6]T{1}
	for i, delta := range d {
		var next [6]T
		coefficient := T(1)
		for k := 0; k < 6; k++ {
			for j := k; j < 6; j++ {
				next[j] = next[j] + T(p[j-k]*coefficient)
			}
			exponent := 0.5
			if i == 3 {
				exponent = 1
			} else if rd && i == 2 && len(d) == 3 {
				exponent = 1.5
			}
			coefficient = coefficient * delta * T(float64(k)+exponent) / T(k+1)
		}
		p = next
	}
	s := T(0)
	numerator, offset := 1, 1
	if rd {
		numerator, offset = 3, 3
	}
	for n, c := range p {
		s = s + T(c*T(numerator)/T(2*n+offset))
	}
	return s
}

func symmetric[T Float](a [3]T, rd bool) (T, error) {
	q := T(0.25)
	sum, weight := T(0), T(1)
	tolerance := sqrt(sqrt(epsilon[T]())) * q
	for i := 0; i < 1000; i++ {
		mean := a[0]/3 + a[1]/3 + a[2]/3
		var d, roots [3]T
		converged := true
		for j, v := range a {
			d[j] = (mean - v) / mean
			if !(abs(d[j]) <= tolerance) {
				converged = false
			}
		}
		if converged {
			tail := symmetricSeries(d[:], rd) / sqrt(mean)
			if rd {
				return value(3*sum + T(weight*(tail/mean)))
			}
			return value(tail)
		}
		for j, v := range a {
			roots[j] = sqrt(v)
		}
		lambda4 := T((roots[0]*q)*roots[1]) + T((roots[1]*q)*roots[2]) + T((roots[2]*q)*roots[0])
		if rd {
			sum = sum + T((weight/roots[2])*q/(T(a[2]*q)+lambda4))
			weight = weight * q
		}
		for j, v := range a {
			a[j] = T(v*q) + lambda4
		}
	}
	return 0, &NoConvergenceError{Reason: "Carlson duplication after 1000 steps"}
}

func checkNonnegative[T Float](a [3]T) error {
	for i, name := range [3]string{"x", "y", "z"} {
		if e := checkFinite(name, a[i]); e != nil {
			return e
		}
		if e := checkRange(name, a[i], 0, maxFloat[T]()); e != nil {
			return e
		}
	}
	return nil
}

func checkCarlson[T Float](a [3]T, rd bool) error {
	if e := checkNonnegative(a); e != nil {
		return e
	}
	zeros := 0
	for _, v := range a {
		if v == 0 {
			zeros++
		}
	}
	if zeros > 1 || (rd && a[2] == 0) {
		name := "x"
		if rd && a[2] == 0 {
			name = "z"
		}
		return &InvalidInputError{Name: name, Reason: "singular Carlson arguments"}
	}
	return nil
}

// CarlsonRf returns RF(x,y,z)=1/2 integral_0^inf dt/sqrt((t+x)(t+y)(t+z)).
// Units are argument^(-1/2). InvalidInputError names a nonfinite, negative or
// singular argument; NoValueError denotes overflow; NoConvergenceError iteration failure.
func CarlsonRf[T Float](x, y, z T) (T, error) {
	if e := checkCarlson([3]T{x, y, z}, false); e != nil {
		return 0, e
	}
	return symmetric([3]T{x, y, z}, false)
}

// CarlsonRd returns RD(x,y,z)=3/2 integral_0^inf dt/((t+z)*sqrt((t+x)(t+y)(t+z))).
// Units are argument^(-3/2). InvalidInputError names invalid nonnegative arguments
// (z must be positive); NoValueError denotes overflow; NoConvergenceError iteration failure.
func CarlsonRd[T Float](x, y, z T) (T, error) {
	if e := checkCarlson([3]T{x, y, z}, true); e != nil {
		return 0, e
	}
	return symmetric([3]T{x, y, z}, true)
}

// CarlsonRc returns RC(x,y)=RF(x,y,y), in argument^(-1/2) units.
// Negative y selects the real Cauchy principal value. InvalidInputError names
// nonfinite arguments, x<0 or y=0; NoValueError denotes overflow;
// NoConvergenceError denotes failure after 1000 duplication steps.
func CarlsonRc[T Float](x, y T) (T, error) {
	if e := checkFinite("x", x); e != nil {
		return 0, e
	}
	if e := checkRange("x", x, 0, maxFloat[T]()); e != nil {
		return 0, e
	}
	if e := checkFinite("y", y); e != nil {
		return 0, e
	}
	if y == 0 {
		return 0, &InvalidInputError{Name: "y", Reason: "must be nonzero"}
	}
	if y < 0 {
		if x == 0 {
			return 0, nil
		}
		scale := T(1)
		if fmax(x, -y) > maxFloat[T]()*0.5 {
			scale = 0.5
		}
		d := x*scale - y*scale
		r, e := CarlsonRc(d, -y*scale)
		if e != nil {
			return 0, e
		}
		return value((sqrt(x) / sqrt(d)) * r * scale)
	}
	q := T(0.25)
	for i := 0; i < 1000; i++ {
		mean := x/3 + (y/3)*2
		dx, dy := (mean-x)/mean, (mean-y)/mean
		if fmax(abs(dx), abs(dy)) <= sqrt(sqrt(epsilon[T]()))*q {
			return value(symmetricSeries([]T{dx, dy, dy}, false) / sqrt(mean))
		}
		lambda4 := T((sqrt(x)*0.5)*sqrt(y)) + y*q
		x = T(x*q) + lambda4
		y = T(y*q) + lambda4
	}
	return 0, &NoConvergenceError{Reason: "RC duplication after 1000 steps"}
}

func incomplete[T Float](phi, m T, second bool) (T, error) {
	if e := checkFinite("phi", phi); e != nil {
		return 0, e
	}
	if e := checkM(m); e != nil {
		return 0, e
	}
	if m == 0 {
		return phi, nil
	}
	j := round(phi / T(math.Pi))
	t := phi - j*T(math.Pi)
	if m == 1 && !second && (j != 0 || abs(t) >= T(math.Pi/2)) {
		return 0, &NoValueError{Reason: "F crosses a singularity at m=1"}
	}
	s := sin(t)
	if m == 1 && second {
		return value(s + 2*j)
	}
	c := cos(t)
	y := 1 - m*s*s
	if m > 0 {
		y = (1 - m) + T(m*c*c)
	}
	rf, e := CarlsonRf(c*c, y, T(1))
	if e != nil {
		return 0, e
	}
	local := s * rf
	if second {
		rd, e := CarlsonRd(c*c, y, T(1))
		if e != nil {
			return 0, e
		}
		local = local - m*s*s*s*rd/3
	}
	if j == 0 {
		return value(local)
	}
	var complete T
	if second {
		complete, e = Ellipe(m)
	} else {
		complete, e = Ellipk(m)
	}
	if e != nil {
		return 0, e
	}
	return value(local + T(2*j*complete))
}

// Ellipf returns F(phi|m)=integral_0^phi dt/sqrt(1-m*sin(t)^2), dimensionless;
// phi is in radians. InvalidInputError names invalid phi or m (m<=1);
// NoValueError denotes an m=1 singularity or overflow; NoConvergenceError iteration failure.
func Ellipf[T Float](phi, m T) (T, error) { return incomplete(phi, m, false) }

// EllipeIncomplete returns E(phi|m)=integral_0^phi sqrt(1-m*sin(t)^2) dt,
// dimensionless, with phi in radians. InvalidInputError names invalid phi or m
// (m<=1); NoValueError denotes overflow; NoConvergenceError iteration failure.
func EllipeIncomplete[T Float](phi, m T) (T, error) { return incomplete(phi, m, true) }

// CarlsonRj returns RJ(x,y,z,p)=3/2 integral_0^inf dt/((t+p)*sqrt((t+x)(t+y)(t+z))).
// Units are argument^(-3/2). InvalidInputError names nonfinite or invalid
// arguments (x,y,z>=0, at most one zero, p>0); NoValueError denotes overflow;
// NoConvergenceError denotes failure after 1000 duplication steps.
func CarlsonRj[T Float](x, y, z, p T) (T, error) {
	if e := checkCarlson([3]T{x, y, z}, false); e != nil {
		return 0, e
	}
	if e := checkFinite("p", p); e != nil {
		return 0, e
	}
	if p <= 0 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be positive"}
	}
	scale := fmax(fmax(fmax(x, y), z), p)
	a := [4]T{x / scale, y / scale, z / scale, p / scale}
	q := T(0.25)
	sum, weight := T(0), T(1)
	for i := 0; i < 1000; i++ {
		mean := T(0)
		for _, v := range a {
			mean = mean + T(v*q)
		}
		var d [4]T
		converged := true
		for j, v := range a {
			d[j] = (mean - v) / mean
			if !(abs(d[j]) <= sqrt(sqrt(epsilon[T]()))*q) {
				converged = false
			}
		}
		if converged {
			return value((3*sum + T(weight*symmetricSeries(d[:], true)/sqrt(mean)/mean)) / sqrt(scale) / scale)
		}
		rx, ry, rz, rp := sqrt(a[0]), sqrt(a[1]), sqrt(a[2]), sqrt(a[3])
		lambda := T(rx*ry) + T(ry*rz) + T(rz*rx)
		alpha := T(a[3]*(rx+ry+rz)) + rx*ry*rz
		betaRoot := rp * (a[3] + lambda)
		rc, e := CarlsonRc(alpha*alpha, betaRoot*betaRoot)
		if e != nil {
			return 0, e
		}
		sum = sum + T(weight*rc)
		weight = weight * q
		for j, v := range a {
			a[j] = (v + lambda) * q
		}
	}
	return 0, &NoConvergenceError{Reason: "RJ duplication after 1000 steps"}
}

// CarlsonRg returns RG=(z*RF-(x-z)*(y-z)*RD/3+sqrt(x*y/z))/2,
// in argument^(1/2) units, with continuous limits at zero arguments.
// InvalidInputError names nonfinite or negative arguments; NoValueError denotes
// overflow; NoConvergenceError denotes failure of RF or RD duplication.
func CarlsonRg[T Float](x, y, z T) (T, error) {
	if e := checkNonnegative([3]T{x, y, z}); e != nil {
		return 0, e
	}
	if x > y {
		x, y = y, x
	}
	if y > z {
		y, z = z, y
	}
	if x > y {
		x, y = y, x
	}
	if y == 0 {
		return sqrt(z) * 0.5, nil
	}
	x, y = x/z, y/z
	if y == 0 {
		return sqrt(z) * 0.5, nil
	}
	rf, e := CarlsonRf(x, y, T(1))
	if e != nil {
		return 0, e
	}
	rd, e := CarlsonRd(x, y, T(1))
	if e != nil {
		return 0, e
	}
	return value((rf - (x-1)*(y-1)*rd/3 + T(sqrt(x)*sqrt(y))) * 0.5 * sqrt(z))
}

func checkN[T Float](n T) error {
	if e := checkFinite("n", n); e != nil {
		return e
	}
	return checkRange("n", n, -maxFloat[T](), 1-epsilon[T]()*0.5)
}

// Ellippi returns Pi(n|m)=integral_0^(pi/2) dt/((1-n*sin(t)^2)*sqrt(1-m*sin(t)^2)),
// dimensionless. InvalidInputError names nonfinite n,m or n>=1,m>=1;
// NoValueError denotes overflow; NoConvergenceError denotes duplication failure.
func Ellippi[T Float](n, m T) (T, error) {
	if e := checkN(n); e != nil {
		return 0, e
	}
	if e := checkM(m); e != nil {
		return 0, e
	}
	if m == 1 {
		return 0, &InvalidInputError{Name: "m", Reason: "must be less than one"}
	}
	rf, e := CarlsonRf(T(0), 1-m, T(1))
	if e != nil {
		return 0, e
	}
	rj, e := CarlsonRj(T(0), 1-m, T(1), 1-n)
	if e != nil {
		return 0, e
	}
	return value(rf + T(n/3*rj))
}

// EllippiIncomplete returns Pi(n;phi|m)=integral_0^phi
// dt/((1-n*sin(t)^2)*sqrt(1-m*sin(t)^2)), dimensionless, with phi in radians.
// InvalidInputError names nonfinite inputs, n>=1 or m>1; NoValueError denotes
// an m=1 singularity or overflow; NoConvergenceError denotes duplication failure.
func EllippiIncomplete[T Float](n, phi, m T) (T, error) {
	if e := checkN(n); e != nil {
		return 0, e
	}
	if e := checkFinite("phi", phi); e != nil {
		return 0, e
	}
	if e := checkM(m); e != nil {
		return 0, e
	}
	j := round(phi / T(math.Pi))
	t := phi - j*T(math.Pi)
	if m == 1 && (j != 0 || abs(t) >= T(math.Pi/2)) {
		return 0, &NoValueError{Reason: "Pi crosses a singularity at m=1"}
	}
	s, c := sin(t), cos(t)
	y := 1 - m*s*s
	if m > 0 {
		y = (1 - m) + T(m*c*c)
	}
	p := 1 - n*s*s
	if n > 0 {
		p = (1 - n) + T(n*c*c)
	}
	rf, e := CarlsonRf(c*c, y, T(1))
	if e != nil {
		return 0, e
	}
	rj, e := CarlsonRj(c*c, y, T(1), p)
	if e != nil {
		return 0, e
	}
	local := T(s*rf) + T((n/3)*s*s*s*rj)
	if j == 0 {
		return value(local)
	}
	pi, e := Ellippi(n, m)
	if e != nil {
		return 0, e
	}
	return value(local + T(2*j*pi))
}
