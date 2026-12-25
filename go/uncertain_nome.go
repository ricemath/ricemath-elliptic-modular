package ellipticmodular

import "math"

// Uncertain forms of Nome and ParameterFromNome.

func nomeSeries64(m float64) float64 {
	kp := math.Sqrt(1 - m)
	r := math.Sqrt(kp)
	onePlusR := 1 + r
	lam := m / (2 * (1 + kp) * (onePlusR * onePlusR))
	l2 := lam * lam
	l4 := l2 * l2
	return lam * (1 + l4*(2+l4*(15+l4*(150+l4*1707))))
}

func nomeAgm64(m float64) (float64, error) {
	g1, err := agm(1.0, math.Sqrt(1-m))
	if err != nil {
		return 0, err
	}
	g2, err := agm(1.0, math.Sqrt(m))
	if err != nil {
		return 0, err
	}
	return math.Exp(-math.Pi * g1 / g2), nil
}

func thetaNullSums64(q float64) (s2, s3 float64, err error) {
	q2 := q * q
	p := q
	t2, t3 := 1.0, 1.0
	s2, s3 = 1, 1
	for i := 0; i < 60; i++ {
		t3 *= p
		t2 = t2 * p * q
		s2 += t2
		s3 += 2 * t3
		if t3 < 0x1p-52/8 {
			return s2, s3, nil
		}
		p *= q2
	}
	return 0, 0, &NoConvergenceError{Reason: "the theta-null sums of the parameter"}
}

func nomeStep(m, u float64) []seamStep {
	if !(u > 0 && math.Abs(m-0.5) <= 2*u) {
		return nil
	}
	a := nomeSeries64(0.5)
	raw := 0.0
	if b, err := nomeAgm64(0.5); err == nil {
		raw = math.Abs(a - b)
	}
	if raw <= stepFloor(a) {
		raw = 0
	}
	return []seamStep{{"m", raw}}
}

func nomeSlope(m float64) float64 {
	if m <= 0 {
		return 1.0 / 16
	}
	if m >= 1 {
		return math.Inf(1)
	}
	q, e1 := Nome(m)
	k, e2 := Ellipk(m)
	if e1 != nil || e2 != nil {
		return math.NaN()
	}
	return math.Pi * math.Pi * q / (4 * m * (1 - m) * k * k)
}

func pfnStep(q, u float64) []seamStep {
	if !(u > 0 && math.Abs(q-0.9) <= 2*u) {
		return nil
	}
	raw := 0.0
	if s2, s3, err := thetaNullSums64(0.9); err == nil {
		r := s2 / s3
		r2 := r * r
		raw = math.Abs(1 - 16*0.9*(r2*r2))
	}
	if raw <= stepFloor(1) {
		raw = 0
	}
	return []seamStep{{"q", raw}}
}

func pfnSlope(q float64) float64 {
	if q <= 0 {
		return 16
	}
	if q >= 0.9 {
		return 0
	}
	s2, s3, err := thetaNullSums64(q)
	if err != nil {
		return math.NaN()
	}
	s4, t, p, q2, sign := 1.0, 1.0, q, q*q, -1.0
	for i := 0; i < 60; i++ {
		t *= p
		s4 += 2 * sign * t
		sign = -sign
		if t < 0x1p-52*1e-6 {
			break
		}
		p *= q2
	}
	s22, rr := s2*s2, s4/s3
	rr2 := rr * rr
	return 16 * (s22 * s22) * (rr2 * rr2)
}

// oneInput finishes a function of one input with a slope and an optional seam step.
func oneInput[T Float](name string, v, s []T, r [][]T, strict bool, plain func() (T, error),
	slope func(float64) float64, step func(a, u float64) []seamStep,
) (Propagated[T], error) {
	if err := checkLens(1, v, s); err != nil {
		return Propagated[T]{}, err
	}
	u := float64(s[0])
	if !(u >= 0 && finite64(u)) {
		return Propagated[T]{}, &BadStdDevError{Input: name}
	}
	pv, err := plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	a := float64(v[0])
	g, st := slope(a), step(a, u)
	r64 := matF64(r)
	if r64 != nil {
		if err = checkCorrelation(r64, 1); err != nil {
			return Propagated[T]{}, err
		}
	}
	warning, err := nearLimit(name, a, u, 0, 1)
	if err != nil {
		return Propagated[T]{}, err
	}
	if (strict || u > 0) && !finite64(g) {
		return Propagated[T]{}, unavail(slopeReason(name))
	}
	if u == 0 && !finite64(g) {
		g = 0
	}
	base, err := propagateStdDev([]float64{g}, []float64{u}, nil)
	if err != nil {
		return Propagated[T]{}, err
	}
	std, scale := base, 1.0
	for _, x := range st {
		var w *Warning
		std, scale, w, err = seamResult(x.name, x.s, base)
		if err != nil {
			return Propagated[T]{}, err
		}
		if warning == nil {
			warning = w
		}
	}
	return toPropagated(pv, assembled{std: std, grad: []float64{g * scale}, warning: warning})
}

func nomeCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return oneInput("m", v, s, r, strict, func() (T, error) { return Nome(v[0]) }, nomeSlope, nomeStep)
}

func pfnCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return oneInput("q", v, s, r, strict, func() (T, error) { return ParameterFromNome(v[0]) }, pfnSlope, pfnStep)
}

// NomePropagate is the Propagate form of NomeU.
func NomePropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) { return nomeCore(v, s, r, true) }

// NomeU is Nome for a Measured input m.
func NomeU[T Float](m Measured[T]) (Uncertain[T], error) { return uOne(nomeCore[T], m) }

// ParameterFromNomePropagate is the Propagate form of ParameterFromNomeU.
func ParameterFromNomePropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return pfnCore(v, s, r, true)
}

// ParameterFromNomeU is ParameterFromNome for a Measured input q.
func ParameterFromNomeU[T Float](q Measured[T]) (Uncertain[T], error) { return uOne(pfnCore[T], q) }
