package ellipticmodular

import "math"

// reduceMaxSteps is the largest number of steps of the rule of ReduceTau.
const reduceMaxSteps = 1000

// Reduced is the result of ReduceTau: the reduced point and the matrix that maps tau to it.
// Tau' = (A tau + B)/(C tau + D) with A D - B C = 1, and C > 0 or (C = 0 and D = 1).
// EtaRoot is the index r (0 to 23) of the 24th root of unity of the eta transformation:
// eta(tau') = exp(i pi r/12) sqrt(C tau + D) eta(tau), principal square root.
// The point is dimensionless.
type Reduced[T Float] struct {
	Tau        Complex[T] // Tau is the reduced point tau'.
	A, B, C, D int64      // A, B, C, D are the entries of the matrix.
	EtaRoot    uint8      // EtaRoot is the index r of exp(i pi r/12).
}

// AutomorphyFactor returns the dimensionless factor C tau + D at the input point tau,
// with Re = fma(C, Re tau, D) (one rounding). It checks nothing and returns no errors.
func (r Reduced[T]) AutomorphyFactor(tau Complex[T]) Complex[T] {
	c, d := T(float64(r.C)), T(float64(r.D))
	return NewComplex(mulAdd(c, tau.Re, d), c*tau.Im)
}

// mobius returns (a tau + b)/(c tau + d) with one rounding (fma) per numerator or denominator part.
func mobius[T Float](x, y T, m [4]T) Complex[T] {
	num := NewComplex(mulAdd(m[0], x, m[1]), m[0]*y)
	return num.Div(NewComplex(mulAdd(m[2], x, m[3]), m[2]*y))
}

func mod24(v int64) int64 {
	r := v % 24
	if r < 0 {
		r += 24
	}
	return r
}

// reduceSteps runs the shift and inversion steps; it returns the matrix, the shift sum and the phase.
func reduceSteps[T Float](x, y T) (m [4]T, nmod int64, phase T, err error) {
	limit := scalbn(T(1), 53)
	if is32[T]() {
		limit = scalbn(T(1), 24)
	}
	threshold := 1 - T(8*epsilon[T]())
	m = [4]T{1, 0, 0, 1}
	for range reduceMaxSteps {
		t := mobius(x, y, m)
		if n := round(t.Re); n != 0 {
			m[0] -= T(n * m[2])
			m[1] -= T(n * m[3])
			if abs(m[0]) >= limit || abs(m[1]) >= limit {
				return m, 0, 0, &UnsupportedError{Name: "tau", Reason: "the matrix of the reduction is not exact in the type"}
			}
			nmod = mod24(nmod - mod24(int64(float64(n))))
			t = mobius(x, y, m)
		}
		if t.NormSqr() < threshold {
			phase += T((t.Arg() - T(math.Pi/2)) * 0.5)
			m = [4]T{-m[2], -m[3], m[0], m[1]}
			continue
		}
		return m, nmod, phase, nil
	}
	return m, 0, 0, &NoConvergenceError{Reason: "the reduction to the fundamental domain"}
}

// ReduceTau reduces the dimensionless tau (Im tau > 0) to the fundamental domain
// |Re tau'| <= 1/2, |tau'| >= 1 (within the rounding of the type).
// Each step takes t = (a tau + b)/(c tau + d) from the input tau and the matrix,
// n = round(Re t) (half-way away from 0), then a -= n c, b -= n d; when |t|² < 1 - 8 eps
// the map t -> -1/t gives (a,b,c,d) = (-c,-d,a,b). At the end the sign makes C > 0, or
// C = 0 and D = 1. The eta root sums -n per shift and (arg t - pi/2)/2 per inversion,
// less the angle of sqrt(C tau + D), in units of pi/12, rounded.
// Errors: InvalidInputError "tau" (a part is not finite, or Im tau <= 0);
// UnsupportedError "tau" (a matrix entry reaches 2^24 for float32, 2^53 for float64);
// NoConvergenceError (more than 1000 steps); NoValueError (a nonfinite reduced point).
func ReduceTau[T Float](tau Complex[T]) (Reduced[T], error) {
	if err := checkFiniteC("tau", tau); err != nil {
		return Reduced[T]{}, err
	}
	x, y := tau.Re, tau.Im
	if y <= 0 {
		return Reduced[T]{}, &InvalidInputError{Name: "tau", Reason: "Im tau must be greater than 0"}
	}
	m, nmod, phase, err := reduceSteps(x, y)
	if err != nil {
		return Reduced[T]{}, err
	}
	if m[2] < 0 || (m[2] == 0 && m[3] < 0) {
		m = [4]T{-m[0], -m[1], -m[2], -m[3]}
	}
	s := NewComplex(mulAdd(m[2], x, m[3]), m[2]*y)
	rr := T(phase-T(s.Arg()*0.5)) * 12 / T(math.Pi)
	root := mod24(nmod + int64(float64(round(rr))))
	point, err := valueC(mobius(x, y, m))
	if err != nil {
		return Reduced[T]{}, err
	}
	i := func(v T) int64 { return int64(float64(v)) }
	// root is already in [0, 23]; the mask makes the byte conversion explicitly bounded.
	return Reduced[T]{Tau: point, A: i(m[0]), B: i(m[1]), C: i(m[2]), D: i(m[3]), EtaRoot: uint8(root & 0xff)}, nil
}
