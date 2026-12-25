package ellipticmodular

import (
	"errors"
	"math"
)

// Uncertain forms of the Jacobi functions (inputs u or x, then m).

const (
	dAm = iota
	dSn
	dCn
	dDn
	dEps
	dZeta
)

func jacobiPartials(u, m float64) ([6][2]float64, error) {
	var d [6][2]float64
	sn, cn, dn, phi, err := jacobiValues(u, m)
	if err != nil {
		return d, err
	}
	fm := incompleteGrad(phi, m, false)[1]
	em := incompleteGrad(phi, m, true)[1]
	phiM := -dn * fm
	dnM := -sn*sn/(2*dn) - m*sn*cn*phiM/dn
	epsM := em + dn*phiM
	var zetaU, zetaM float64
	if m >= 1 {
		if u != 0 {
			zetaM = math.Copysign(math.Inf(1), u)
		}
		zetaU = dn * dn
	} else {
		e, err := Ellipe(m)
		if err != nil {
			return d, err
		}
		k, err := Ellipk(m)
		if err != nil {
			return d, err
		}
		dk, de := completeDeriv(m)
		ratioM := (de*k - e*dk) / (k * k)
		if u != 0 {
			zetaM = epsM - u*ratioM
		}
		zetaU = dn*dn - e/k
	}
	d[dAm] = [2]float64{dn, phiM}
	d[dSn] = [2]float64{cn * dn, cn * phiM}
	d[dCn] = [2]float64{-sn * dn, -sn * phiM}
	d[dDn] = [2]float64{-m * sn * cn, dnM}
	d[dEps] = [2]float64{dn * dn, epsM}
	d[dZeta] = [2]float64{zetaU, zetaM}
	return d, nil
}

func prepCommon[T Float](v, s []T, r [][]T, names []string) (u []float64, r64 [][]float64, err error) {
	if err = checkLens(2, v, s); err != nil {
		return nil, nil, err
	}
	u = toF64(s)
	if err = checkSds(names, u); err != nil {
		return nil, nil, err
	}
	r64 = matF64(r)
	if r64 != nil {
		if err = checkCorrelation(r64, 2); err != nil {
			return nil, nil, err
		}
	}
	return u, r64, nil
}

var (
	reasonsUM = [2]string{"input `u` has no finite single derivative", "input `m` has no finite single derivative"}
	reasonsXM = [2]string{"input `x` has no finite single derivative", "input `m` has no finite single derivative"}
	namesUM   = []string{"u", "m"}
	namesXM   = []string{"x", "m"}
)

func jacFinish[T Float](value T, g [2]float64, u []float64, r [][]float64, warning *Warning, strict bool,
	reasons [2]string, step *float64,
) (Propagated[T], error) {
	for i := range g {
		if !finite64(g[i]) && (strict || u[i] > 0) {
			return Propagated[T]{}, unavail(reasons[i])
		}
	}
	sd, err := propagateStdDev(g[:], u, r)
	if err != nil {
		return Propagated[T]{}, err
	}
	scale := 1.0
	if step != nil {
		var w *Warning
		sd, scale, w, err = seamResult("m", *step, sd)
		if err != nil {
			return Propagated[T]{}, err
		}
		warning = w
	}
	a := assembled{std: sd, grad: []float64{g[0] * scale, g[1] * scale}, warning: warning}
	return toPropagated(value, a)
}

func jacobiPrepare[T Float](v, s []T, r [][]T) (u []float64, r64 [][]float64, w *Warning, err error) {
	u, r64, err = prepCommon(v, s, r, namesUM)
	if err != nil {
		return
	}
	if err = checkFinite("m", v[1]); err != nil {
		return
	}
	if err = checkRange("m", v[1], 0, 1); err != nil {
		return
	}
	if err = checkFinite("u", v[0]); err != nil {
		return
	}
	w, err = nearLimit("m", float64(v[1]), u[1], 0, 1)
	return
}

func jacobiOne[T Float](v, s []T, r [][]T, strict bool, which int, plain func(u, m T) (T, error)) (Propagated[T], error) {
	u, r64, w, err := jacobiPrepare(v, s, r)
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := plain(v[0], v[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	d, err := jacobiPartials(float64(v[0]), float64(v[1]))
	if err != nil {
		return Propagated[T]{}, err
	}
	return jacFinish(value, d[which], u, r64, w, strict, reasonsUM, nil)
}

// threeOutputs gives sn, cn, dn; an output that is unavailable has Output.Err set.
func splitUnavailable[T Float](p Propagated[T], err error) (Propagated[T], error) {
	if err == nil {
		return p, nil
	}
	var ue *UnavailableError
	if errors.As(err, &ue) {
		return Propagated[T]{Output: unavailableOutput[T](err)}, nil
	}
	return Propagated[T]{}, err
}

func jacobiThree[T Float](v, s []T, r [][]T, strict bool) ([3]Propagated[T], error) {
	var out [3]Propagated[T]
	u, r64, w, err := jacobiPrepare(v, s, r)
	if err != nil {
		return out, err
	}
	sn, cn, dn, err := JacobiSnCnDn(v[0], v[1])
	if err != nil {
		return out, err
	}
	d, err := jacobiPartials(float64(v[0]), float64(v[1]))
	if err != nil {
		return out, err
	}
	for i, x := range [3]struct {
		val   T
		which int
	}{{sn, dSn}, {cn, dCn}, {dn, dDn}} {
		p, err := jacFinish(x.val, d[x.which], u, r64, w, strict, reasonsUM, nil)
		if out[i], err = splitUnavailable(p, err); err != nil {
			return out, err
		}
	}
	return out, nil
}

func threeToU[T Float](p [3]Propagated[T], err error) (sn, cn, dn Uncertain[T], e error) {
	return p[0].Output, p[1].Output, p[2].Output, err
}

// JacobiSnCnDnPropagate takes values (u, m), standard deviations and an optional
// correlation matrix. An output that is unavailable has Output.Err set.
func JacobiSnCnDnPropagate[T Float](v, s []T, r [][]T) ([3]Propagated[T], error) {
	return jacobiThree(v, s, r, true)
}

// JacobiSnCnDnU is JacobiSnCnDn for Measured inputs, in the order u, m. An output
// that is unavailable has NaN and an Err field with the reason.
func JacobiSnCnDnU[T Float](u, m Measured[T]) (sn, cn, dn Uncertain[T], err error) {
	v, s := splitMeasured(u, m)
	return threeToU(jacobiThree(v, s, nil, false))
}

func jacobiOneU[T Float](which int, plain func(u, m T) (T, error), u, m Measured[T]) (Uncertain[T], error) {
	return uOne(func(v, s []T, r [][]T, strict bool) (Propagated[T], error) {
		return jacobiOne(v, s, r, strict, which, plain)
	}, u, m)
}

// JacobiSnPropagate is the Propagate form of JacobiSnU.
func JacobiSnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dSn, JacobiSn[T])
}

// JacobiSnU is JacobiSn for Measured inputs, in the order u, m.
func JacobiSnU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dSn, JacobiSn[T], u, m)
}

// JacobiCnPropagate is the Propagate form of JacobiCnU.
func JacobiCnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dCn, JacobiCn[T])
}

// JacobiCnU is JacobiCn for Measured inputs, in the order u, m.
func JacobiCnU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dCn, JacobiCn[T], u, m)
}

// JacobiDnPropagate is the Propagate form of JacobiDnU.
func JacobiDnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dDn, JacobiDn[T])
}

// JacobiDnU is JacobiDn for Measured inputs, in the order u, m.
func JacobiDnU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dDn, JacobiDn[T], u, m)
}

// JacobiAmPropagate is the Propagate form of JacobiAmU.
func JacobiAmPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dAm, JacobiAm[T])
}

// JacobiAmU is JacobiAm for Measured inputs, in the order u, m.
func JacobiAmU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dAm, JacobiAm[T], u, m)
}

// JacobiEpsilonPropagate is the Propagate form of JacobiEpsilonU.
func JacobiEpsilonPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dEps, JacobiEpsilon[T])
}

// JacobiEpsilonU is JacobiEpsilon for Measured inputs, in the order u, m.
func JacobiEpsilonU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dEps, JacobiEpsilon[T], u, m)
}

// JacobiZetaPropagate is the Propagate form of JacobiZetaU.
func JacobiZetaPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return jacobiOne(v, s, r, true, dZeta, JacobiZeta[T])
}

// JacobiZetaU is JacobiZeta for Measured inputs, in the order u, m.
func JacobiZetaU[T Float](u, m Measured[T]) (Uncertain[T], error) {
	return jacobiOneU(dZeta, JacobiZeta[T], u, m)
}

// --- any m ---

func sncndn64(u, m float64) (s, c, d float64, err error) {
	s, c, d, _, err = jacobiValues(u, m)
	return
}

func anyMPartials(u, m float64) ([3][2]float64, error) {
	var out [3][2]float64
	switch {
	case m > 1:
		r := math.Sqrt(m)
		w, mu := u*r, 1/m
		d, err := jacobiPartials(w, mu)
		if err != nil {
			return out, err
		}
		s, _, _, err := sncndn64(w, mu)
		if err != nil {
			return out, err
		}
		tot := func(g [2]float64) [2]float64 { return [2]float64{g[0] * r, g[0]*u/(2*r) - g[1]/(m*m)} }
		ts := tot(d[dSn])
		out = [3][2]float64{{ts[0] / r, ts[1]/r - s/(2*r*m)}, tot(d[dDn]), tot(d[dCn])}
	case m < 0:
		n := 1 - m
		r := math.Sqrt(n)
		w, mu := u*r, -m/n
		d, err := jacobiPartials(w, mu)
		if err != nil {
			return out, err
		}
		s, c, dd, err := sncndn64(w, mu)
		if err != nil {
			return out, err
		}
		tot := func(g [2]float64) [2]float64 { return [2]float64{g[0] * r, -g[0]*u/(2*r) - g[1]/(n*n)} }
		ts, tc, td := tot(d[dSn]), tot(d[dCn]), tot(d[dDn])
		out[0] = [2]float64{
			ts[0]/(dd*r) - s*td[0]/(dd*dd*r),
			ts[1]/(dd*r) - s*td[1]/(dd*dd*r) + s/(dd*2*r*n),
		}
		out[1] = [2]float64{(tc[0] - c*td[0]/dd) / dd, (tc[1] - c*td[1]/dd) / dd}
		out[2] = [2]float64{-td[0] / (dd * dd), -td[1] / (dd * dd)}
	default:
		d, err := jacobiPartials(u, m)
		if err != nil {
			return out, err
		}
		out = [3][2]float64{d[dSn], d[dCn], d[dDn]}
	}
	return out, nil
}

func anyMStep(u, m0 float64) ([3]float64, error) {
	s0, c0, d0, err := sncndn64(u, m0)
	if err != nil {
		return [3]float64{}, err
	}
	var s1, c1, d1 float64
	if m0 >= 1 {
		s, c, d, err := sncndn64(u, 1/m0)
		if err != nil {
			return [3]float64{}, err
		}
		s1, c1, d1 = s/math.Sqrt(m0), d, c
	} else {
		n := 1 - m0
		r := math.Sqrt(n)
		s, c, d, err := sncndn64(u*r, -m0/n)
		if err != nil {
			return [3]float64{}, err
		}
		s1, c1, d1 = s/(d*r), c/d, 1/d
	}
	return [3]float64{math.Abs(s0 - s1), math.Abs(c0 - c1), math.Abs(d0 - d1)}, nil
}

func anyMOutputs[T Float](v, s []T, r [][]T, strict bool) ([3]Propagated[T], error) {
	var out [3]Propagated[T]
	u, r64, err := prepCommon(v, s, r, namesUM)
	if err != nil {
		return out, err
	}
	sn, cn, dn, err := JacobiSnCnDnAnyM(v[0], v[1])
	if err != nil {
		return out, err
	}
	uu, mm := float64(v[0]), float64(v[1])
	g, err := anyMPartials(uu, mm)
	if err != nil {
		return out, err
	}
	var step *[3]float64
	if u[1] > 0 {
		for _, m0 := range [2]float64{0, 1} {
			if math.Abs(mm-m0) <= 2*u[1] {
				st, err := anyMStep(uu, m0)
				if err != nil {
					return out, err
				}
				if step != nil {
					for i := range st {
						st[i] = math.Max(step[i], st[i])
					}
				}
				step = &st
			}
		}
	}
	for i, value := range [3]T{sn, cn, dn} {
		var st *float64
		if step != nil {
			x := step[i]
			st = &x
		}
		p, err := jacFinish(value, g[i], u, r64, nil, strict, reasonsUM, st)
		if out[i], err = splitUnavailable(p, err); err != nil {
			return out, err
		}
	}
	return out, nil
}

func anyMOne[T Float](v, s []T, r [][]T, strict bool, which int) (Propagated[T], error) {
	all, err := anyMOutputs(v, s, r, strict)
	if err != nil {
		return Propagated[T]{}, err
	}
	if all[which].Output.Err != nil {
		return Propagated[T]{}, all[which].Output.Err
	}
	return all[which], nil
}

func anyMOneU[T Float](which int, u, m Measured[T]) (Uncertain[T], error) {
	return uOne(func(v, s []T, r [][]T, strict bool) (Propagated[T], error) {
		return anyMOne(v, s, r, strict, which)
	}, u, m)
}

// JacobiSnAnyMPropagate is the Propagate form of JacobiSnAnyMU.
func JacobiSnAnyMPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return anyMOne(v, s, r, true, 0)
}

// JacobiSnAnyMU is JacobiSnAnyM for Measured inputs, in the order u, m.
func JacobiSnAnyMU[T Float](u, m Measured[T]) (Uncertain[T], error) { return anyMOneU(0, u, m) }

// JacobiCnAnyMPropagate is the Propagate form of JacobiCnAnyMU.
func JacobiCnAnyMPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return anyMOne(v, s, r, true, 1)
}

// JacobiCnAnyMU is JacobiCnAnyM for Measured inputs, in the order u, m.
func JacobiCnAnyMU[T Float](u, m Measured[T]) (Uncertain[T], error) { return anyMOneU(1, u, m) }

// JacobiDnAnyMPropagate is the Propagate form of JacobiDnAnyMU.
func JacobiDnAnyMPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return anyMOne(v, s, r, true, 2)
}

// JacobiDnAnyMU is JacobiDnAnyM for Measured inputs, in the order u, m.
func JacobiDnAnyMU[T Float](u, m Measured[T]) (Uncertain[T], error) { return anyMOneU(2, u, m) }

// JacobiSnCnDnAnyMPropagate is the Propagate form of JacobiSnCnDnAnyMU.
func JacobiSnCnDnAnyMPropagate[T Float](v, s []T, r [][]T) ([3]Propagated[T], error) {
	return anyMOutputs(v, s, r, true)
}

// JacobiSnCnDnAnyMU is JacobiSnCnDnAnyM for Measured inputs, in the order u, m.
func JacobiSnCnDnAnyMU[T Float](u, m Measured[T]) (sn, cn, dn Uncertain[T], err error) {
	v, s := splitMeasured(u, m)
	return threeToU(anyMOutputs(v, s, nil, false))
}

// --- inverse functions ---

func fM(phi, m float64) float64 { return incompleteGrad(phi, m, false)[1] }

func arcPartials(which int, x, m float64) [2]float64 {
	c := (1 - x) * (1 + x)
	switch which {
	case 0:
		return [2]float64{1 / math.Sqrt(c*(1-m*x*x)), fM(math.Asin(x), m)}
	case 1:
		return [2]float64{-1 / math.Sqrt(c*(1-m*c)), fM(math.Atan2(math.Sqrt(c), x), m)}
	}
	k := math.Sqrt(1 - m)
	lo := (x - k) * (x + k)
	s := math.Min(math.Sqrt(c/m), 1)
	cosPhi := math.Sqrt(lo / m)
	gm := fM(math.Asin(s), m) - (s/cosPhi)/(2*m*x)
	return [2]float64{-1 / math.Sqrt(c*lo), gm}
}

func arcCore[T Float](v, s []T, r [][]T, strict bool, which int, plain func(x, m T) (T, error)) (Propagated[T], error) {
	u, r64, err := prepCommon(v, s, r, namesXM)
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := plain(v[0], v[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	x, m := float64(v[0]), float64(v[1])
	xlo, xhi := -1.0, 1.0
	mlo := 0.0
	if which == 2 {
		xlo, xhi = math.Sqrt(1-m), 1
		mlo = math.Max(1-x*x, 0)
	}
	w := near64("x", x, u[0], xlo, xhi)
	if w == nil {
		w = near64("m", m, u[1], mlo, 1)
	}
	return jacFinish(value, arcPartials(which, x, m), u, r64, w, strict, reasonsXM, nil)
}

func arcU[T Float](which int, plain func(x, m T) (T, error), x, m Measured[T]) (Uncertain[T], error) {
	return uOne(func(v, s []T, r [][]T, strict bool) (Propagated[T], error) {
		return arcCore(v, s, r, strict, which, plain)
	}, x, m)
}

// JacobiArcsnPropagate is the Propagate form of JacobiArcsnU.
func JacobiArcsnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return arcCore(v, s, r, true, 0, JacobiArcsn[T])
}

// JacobiArcsnU is JacobiArcsn for Measured inputs, in the order x, m.
func JacobiArcsnU[T Float](x, m Measured[T]) (Uncertain[T], error) {
	return arcU(0, JacobiArcsn[T], x, m)
}

// JacobiArccnPropagate is the Propagate form of JacobiArccnU.
func JacobiArccnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return arcCore(v, s, r, true, 1, JacobiArccn[T])
}

// JacobiArccnU is JacobiArccn for Measured inputs, in the order x, m.
func JacobiArccnU[T Float](x, m Measured[T]) (Uncertain[T], error) {
	return arcU(1, JacobiArccn[T], x, m)
}

// JacobiArcdnPropagate is the Propagate form of JacobiArcdnU.
func JacobiArcdnPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return arcCore(v, s, r, true, 2, JacobiArcdn[T])
}

// JacobiArcdnU is JacobiArcdn for Measured inputs, in the order x, m.
func JacobiArcdnU[T Float](x, m Measured[T]) (Uncertain[T], error) {
	return arcU(2, JacobiArcdn[T], x, m)
}
