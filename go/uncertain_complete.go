package ellipticmodular

import "math"

// Uncertain forms of the complete and incomplete integrals and of the Carlson
// functions. The value is the plain result; the derivatives are computed in float64.

func completeDeriv(m float64) (dk, de float64) {
	if m >= 1 {
		return math.Inf(1), math.Inf(-1)
	}
	if math.Abs(m) < 0.25 {
		c, mp := 1.0, 1.0
		for n := 1; n < 60; n++ {
			nf := float64(n)
			c *= (2*nf - 1) / (2 * nf)
			term := nf * c * c * mp
			dk += term
			de += term / (1 - 2*nf)
			mp *= m
		}
		return dk * (math.Pi / 2), de * (math.Pi / 2)
	}
	k, ek := Ellipk(m)
	e, ee := Ellipe(m)
	if ek != nil || ee != nil {
		return math.NaN(), math.NaN()
	}
	return (e - (1-m)*k) / (2 * m * (1 - m)), (e - k) / (2 * m)
}

func reducePhi(phi float64) (j, t float64) {
	j = math.Round(phi / math.Pi)
	return j, phi - j*math.Pi
}

func incompleteGrad(phi, m float64, second bool) [2]float64 {
	j, t := reducePhi(phi)
	s, c := math.Sin(t), math.Cos(t)
	var y float64
	if m > 0 {
		y = (1 - m) + m*c*c
	} else {
		y = 1 - m*s*s
	}
	delta := math.Sqrt(y)
	var dmLocal float64
	if second {
		dmLocal = -s * s * s / 6 * rdOrNaN(c*c, y, 1)
	} else {
		dmLocal = s * s * s / 6 * rdOrNaN(c*c, 1, y)
	}
	dk, de := completeDeriv(m)
	dm := dmLocal
	if j != 0 {
		if second {
			dm += 2 * j * de
		} else {
			dm += 2 * j * dk
		}
	}
	if second {
		return [2]float64{delta, dm}
	}
	return [2]float64{1 / delta, dm}
}

func rdOrNaN(x, y, z float64) float64 {
	v, err := CarlsonRd(x, y, z)
	if err != nil {
		return math.NaN()
	}
	return v
}

func rd64(x, y, z float64) float64 {
	v, err := CarlsonRd(x, y, z)
	if err != nil {
		return math.Inf(1)
	}
	return v
}

func romberg(f func(float64) float64, b float64) float64 {
	const a = 0.0
	var prev [14]float64
	h := b - a
	prev[0] = 0.5 * h * (f(a) + f(b))
	last := prev[0]
	for i := 1; i < 14; i++ {
		h *= 0.5
		sum := 0.0
		for k := 1; k < 1<<i; k += 2 {
			sum += f(a + float64(k)*h)
		}
		var cur [14]float64
		cur[0] = 0.5*prev[0] + h*sum
		p := 1.0
		for jx := 1; jx <= i; jx++ {
			p *= 4
			cur[jx] = cur[jx-1] + (cur[jx-1]-prev[jx-1])/(p-1)
		}
		now := cur[i]
		if i > 3 && math.Abs(now-last) <= 1e-14*math.Abs(now) {
			return now
		}
		last = now
		prev = cur
	}
	return last
}

func piPart(n, t, m float64, complete bool) (dn, dm float64) {
	s, c := 1.0, 0.0
	if !complete {
		s, c = math.Sin(t), math.Cos(t)
	}
	var y float64
	if m > 0 {
		y = (1 - m) + m*c*c
	} else {
		y = 1 - m*s*s
	}
	delta := math.Sqrt(y)
	d := 1 - n*s*s
	var f, e, p float64
	var e1, e2, e3 error
	if complete {
		f, e1 = Ellipk(m)
		e, e2 = Ellipe(m)
		p, e3 = Ellippi(n, m)
	} else {
		f, e1 = Ellipf(t, m)
		e, e2 = EllipeIncomplete(t, m)
		p, e3 = EllippiIncomplete(n, t, m)
	}
	if e1 != nil || e2 != nil || e3 != nil {
		return math.NaN(), math.NaN()
	}
	nearN := math.Abs(n-m) <= 1e-2
	closedN := math.Abs(n) > 1e-2 && !nearN
	closedM := !nearN && (complete || math.Abs(1-m) > 1e-3)
	upper := t
	if complete {
		upper = math.Pi / 2
	}
	if closedN {
		dn = (e + (m-n)*f/n + (n*n-m)*p/n - n*s*c*delta/d) / (2 * (m - n) * (n - 1))
	} else {
		dn = romberg(func(th float64) float64 {
			sn := math.Sin(th)
			dd := 1 - n*sn*sn
			return sn * sn / (dd * dd * math.Sqrt(1-m*sn*sn))
		}, upper)
	}
	if closedM {
		dm = (e/(m-1) + p - m*s*c/((m-1)*delta)) / (2 * (n - m))
	} else {
		dm = romberg(func(th float64) float64 {
			sn := math.Sin(th)
			dd := 1 - n*sn*sn
			de := 1 - m*sn*sn
			return 0.5 * sn * sn / (dd * de * math.Sqrt(de))
		}, upper)
	}
	return dn, dm
}

func piIncompleteGrad(n, phi, m float64) [3]float64 {
	j, t := reducePhi(phi)
	s := math.Sin(t)
	d := 1 - n*s*s
	delta := math.Sqrt(1 - m*s*s)
	dn, dm := piPart(n, t, m, false)
	if j != 0 {
		cn, cm := piPart(n, 0, m, true)
		dn += 2 * j * cn
		dm += 2 * j * cm
	}
	return [3]float64{dn, 1 / (d * delta), dm}
}

func phiSeamPoint(phi float64) (p0, dist float64) {
	p0 = math.Pi/2 + math.Round((phi-math.Pi/2)/math.Pi)*math.Pi
	return p0, math.Abs(phi - p0)
}

func phiStep(phi, sd float64, value func(float64) (float64, bool), slope func(float64) float64) []seamStep {
	p0, dist := phiSeamPoint(phi)
	if !(sd > 0 && dist <= 2*sd) {
		return nil
	}
	const h = 1e-5
	s := 0.0
	a, oka := value(p0 - h)
	b, okb := value(p0 + h)
	if oka && okb {
		raw := math.Abs(b - a - h*(slope(p0-h)+slope(p0+h)))
		if raw > stepFloor(a) {
			s = raw
		}
	}
	return []seamStep{{"phi", s}}
}

func mZeroStep(phi, m, sd float64, second bool) []seamStep {
	if !(sd > 0 && math.Abs(m) <= 2*sd) {
		return nil
	}
	f := func(x float64) (float64, error) {
		if second {
			return EllipeIncomplete(phi, x)
		}
		return Ellipf(phi, x)
	}
	s := 0.0
	a, e1 := f(0)
	b, e2 := f(1e-20)
	if e1 == nil && e2 == nil {
		if raw := math.Abs(a - b); raw > stepFloor(a) {
			s = raw
		}
	}
	return []seamStep{{"m", s}}
}

// completeCore runs one complete-family output. grad and steps work in float64.
func completeCore[T Float](names []string, upper []float64, v, s []T, r [][]T, strict bool,
	plain func() (T, error), grad func(a []float64) []float64, steps func(a, u []float64) []seamStep,
	carlson, rcY bool,
) (Propagated[T], error) {
	if err := checkLens(len(names), v, s); err != nil {
		return Propagated[T]{}, err
	}
	a, u := toF64(v), toF64(s)
	if err := checkSds(names, u); err != nil {
		return Propagated[T]{}, err
	}
	pv, err := plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	p := &parts{names: names, upper: upper, vals: a, sds: u, grad: grad(a)}
	if steps != nil {
		p.steps = steps(a, u)
	}
	out, err := assemble(p, matF64(r), strict)
	if err != nil {
		return Propagated[T]{}, err
	}
	if carlson && out.warning == nil {
		for i := range a {
			u2 := 2 * u[i]
			near := a[i]-u2 < 0
			if rcY && i == 1 {
				near = math.Abs(a[i]) < u2
			}
			if near {
				out.warning = &Warning{Kind: WarnNearLimit, Input: names[i]}
				break
			}
		}
	}
	return toPropagated(pv, out)
}

func maxOf[T Float](n int) []float64 {
	up := make([]float64, n)
	m := math.MaxFloat64
	if is32[T]() {
		m = math.MaxFloat32
	}
	for i := range up {
		up[i] = m
	}
	return up
}

var inf1 = []float64{1}

// EllipkPropagate takes values, standard deviations and an optional correlation matrix (nil is the identity).
func EllipkPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellipkCore(v, s, r, true)
}

func ellipkCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore(namesM, inf1, v, s, r, strict,
		func() (T, error) { return Ellipk(v[0]) },
		func(a []float64) []float64 { dk, _ := completeDeriv(a[0]); return []float64{dk} }, nil, false, false)
}

// EllipkU is Ellipk for a Measured input.
func EllipkU[T Float](m Measured[T]) (Uncertain[T], error) {
	return uOne(ellipkCore[T], m)
}

// EllipePropagate is the Propagate form of EllipeU.
func EllipePropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellipeCore(v, s, r, true)
}

func ellipeCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore(namesM, inf1, v, s, r, strict,
		func() (T, error) { return Ellipe(v[0]) },
		func(a []float64) []float64 { _, de := completeDeriv(a[0]); return []float64{de} }, nil, false, false)
}

// EllipeU is Ellipe for a Measured input.
func EllipeU[T Float](m Measured[T]) (Uncertain[T], error) {
	return uOne(ellipeCore[T], m)
}

var (
	namesM    = []string{"m"}
	namesPhiM = []string{"phi", "m"}
	namesXYZ  = []string{"x", "y", "z"}
)

func incompletePropagate[T Float](v, s []T, r [][]T, strict, second bool) (Propagated[T], error) {
	plain := func() (T, error) {
		if second {
			return EllipeIncomplete(v[0], v[1])
		}
		return Ellipf(v[0], v[1])
	}
	grad := func(a []float64) []float64 {
		g := incompleteGrad(a[0], a[1], second)
		return []float64{g[0], g[1]}
	}
	steps := func(a, u []float64) []seamStep {
		value := func(p float64) (float64, bool) {
			var x float64
			var err error
			if second {
				x, err = EllipeIncomplete(p, a[1])
			} else {
				x, err = Ellipf(p, a[1])
			}
			return x, err == nil
		}
		slope := func(p float64) float64 { return incompleteGrad(p, a[1], second)[0] }
		return append(phiStep(a[0], u[0], value, slope), mZeroStep(a[0], a[1], u[1], second)...)
	}
	return completeCore(namesPhiM, []float64{math.Inf(1), 1}, v, s, r, strict, plain, grad, steps, false, false)
}

// EllipfPropagate is the Propagate form of EllipfU.
func EllipfPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellipfCore(v, s, r, true)
}

func ellipfCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return incompletePropagate(v, s, r, strict, false)
}

// EllipfU is Ellipf for Measured inputs, in the order phi, m.
func EllipfU[T Float](phi, m Measured[T]) (Uncertain[T], error) {
	return uOne(ellipfCore[T], phi, m)
}

// EllipeIncompletePropagate is the Propagate form of EllipeIncompleteU.
func EllipeIncompletePropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellipeIncompleteCore(v, s, r, true)
}

func ellipeIncompleteCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return incompletePropagate(v, s, r, strict, true)
}

// EllipeIncompleteU is EllipeIncomplete for Measured inputs, in the order phi, m.
func EllipeIncompleteU[T Float](phi, m Measured[T]) (Uncertain[T], error) {
	return uOne(ellipeIncompleteCore[T], phi, m)
}

// EllippiPropagate is the Propagate form of EllippiU.
func EllippiPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellippiCore(v, s, r, true)
}

func ellippiCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore([]string{"n", "m"}, []float64{1, 1}, v, s, r, strict,
		func() (T, error) { return Ellippi(v[0], v[1]) },
		func(a []float64) []float64 { dn, dm := piPart(a[0], 0, a[1], true); return []float64{dn, dm} },
		nil, false, false)
}

// EllippiU is Ellippi for Measured inputs, in the order n, m.
func EllippiU[T Float](n, m Measured[T]) (Uncertain[T], error) {
	return uOne(ellippiCore[T], n, m)
}

// EllippiIncompletePropagate is the Propagate form of EllippiIncompleteU.
func EllippiIncompletePropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return ellippiIncompleteCore(v, s, r, true)
}

func ellippiIncompleteCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	grad := func(a []float64) []float64 { g := piIncompleteGrad(a[0], a[1], a[2]); return g[:] }
	steps := func(a, u []float64) []seamStep {
		value := func(p float64) (float64, bool) { x, err := EllippiIncomplete(a[0], p, a[2]); return x, err == nil }
		slope := func(p float64) float64 { return piIncompleteGrad(a[0], p, a[2])[1] }
		return phiStep(a[1], u[1], value, slope)
	}
	return completeCore([]string{"n", "phi", "m"}, []float64{1, math.Inf(1), 1}, v, s, r, strict,
		func() (T, error) { return EllippiIncomplete(v[0], v[1], v[2]) }, grad, steps, false, false)
}

// EllippiIncompleteU is EllippiIncomplete for Measured inputs, in the order n, phi, m.
func EllippiIncompleteU[T Float](n, phi, m Measured[T]) (Uncertain[T], error) {
	return uOne(ellippiIncompleteCore[T], n, phi, m)
}

// --- Carlson functions ---

func term(v, g float64) float64 {
	if v == 0 {
		return 0
	}
	return v * g
}

func quadInf(g func(float64) float64, c float64) float64 {
	near := func(w float64) float64 { return g(c*w*w) * 2 * c * w }
	far := func(v float64) float64 {
		if v <= 0 {
			return 0
		}
		return g(c/(v*v)) * 2 * c / (v * v * v)
	}
	return romberg(near, 1) + romberg(far, 1)
}

func closeArgs(a, b float64) bool { return math.Abs(a-b) <= 1e-3*math.Max(a, b) }

func rdDx(x, y, z float64) float64 {
	if closeArgs(x, z) {
		g := func(t float64) float64 {
			return -0.75 / ((t + x) * math.Sqrt(t+x) * math.Sqrt(t+y) * (t + z) * math.Sqrt(t+z))
		}
		return quadInf(g, math.Max(x, z))
	}
	rd := rd64(x, y, z)
	return (rd - rd64(y, z, x)) / (2 * (z - x))
}

func rfGrad(x, y, z float64) []float64 {
	return []float64{-rd64(y, z, x) / 6, -rd64(x, z, y) / 6, -rd64(x, y, z) / 6}
}

func rdGrad(x, y, z float64) []float64 {
	rd := rd64(x, y, z)
	gx, gy := rdDx(x, y, z), rdDx(y, x, z)
	return []float64{gx, gy, (-1.5*rd - term(x, gx) - term(y, gy)) / z}
}

func rcGrad(x, y float64) []float64 {
	rc, err := CarlsonRc(x, y)
	if err != nil {
		rc = math.NaN()
	}
	e := (y - x) / x
	var gx float64
	if y > 0 && x > 0 && math.Abs(e) < 0.25 {
		sum, p := 0.0, 1.0
		for k := 0; k < 40; k++ {
			sum += p / (float64(k) + 1.5)
			p *= -e
		}
		gx = -sum / (4 * x * math.Sqrt(x))
	} else {
		gx = (rc - 1/math.Sqrt(x)) / (2 * (y - x))
	}
	return []float64{gx, (-0.5*rc - term(x, gx)) / y}
}

func rjDx(x, y, z, p, rj float64) float64 {
	if closeArgs(x, p) {
		g := func(t float64) float64 {
			return -0.75 / ((t + p) * (t + x) * math.Sqrt(t+x) * math.Sqrt(t+y) * math.Sqrt(t+z))
		}
		return quadInf(g, math.Max(x, p))
	}
	return (rj - rd64(y, z, x)) / (2 * (p - x))
}

func rjGrad(x, y, z, p float64) []float64 {
	rj, err := CarlsonRj(x, y, z, p)
	if err != nil {
		rj = math.NaN()
	}
	gx, gy, gz := rjDx(x, y, z, p, rj), rjDx(y, x, z, p, rj), rjDx(z, x, y, p, rj)
	return []float64{gx, gy, gz, (-1.5*rj - term(x, gx) - term(y, gy) - term(z, gz)) / p}
}

func rgGrad(x, y, z float64) []float64 {
	a := [3]float64{x, y, z}
	big := 2
	switch {
	case x >= y && x >= z:
		big = 0
	case y >= z:
		big = 1
	}
	var i1, i2 int
	switch big {
	case 0:
		i1, i2 = 1, 2
	case 1:
		i1, i2 = 0, 2
	default:
		i1, i2 = 0, 1
	}
	xs, ys, zs := a[i1], a[i2], a[big]
	g := []float64{math.Inf(1), math.Inf(1), math.Inf(1)}
	if zs > 0 {
		rg, err := CarlsonRg(xs, ys, zs)
		if err != nil {
			rg = math.NaN()
		}
		one := func(u, w float64) float64 {
			if u == 0 {
				return math.Inf(1)
			}
			rd := rd64(u, w, zs)
			head := zs*(-rd64(w, zs, u)/6) - ((w-zs)*rd+(u-zs)*(w-zs)*rdDx(u, w, zs))/3
			return 0.5*head + 0.25*math.Sqrt(w/(u*zs))
		}
		gx, gy := one(xs, ys), one(ys, xs)
		g[i1], g[i2] = gx, gy
		g[big] = (0.5*rg - term(xs, gx) - term(ys, gy)) / zs
	}
	return g
}

// CarlsonRfPropagate is the Propagate form of CarlsonRfU.
func CarlsonRfPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return carlsonRfCore(v, s, r, true)
}

func carlsonRfCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore(namesXYZ, maxOf[T](3), v, s, r, strict,
		func() (T, error) { return CarlsonRf(v[0], v[1], v[2]) },
		func(a []float64) []float64 { return rfGrad(a[0], a[1], a[2]) }, nil, true, false)
}

// CarlsonRfU is CarlsonRf for Measured inputs, in the order x, y, z.
func CarlsonRfU[T Float](x, y, z Measured[T]) (Uncertain[T], error) {
	return uOne(carlsonRfCore[T], x, y, z)
}

// CarlsonRdPropagate is the Propagate form of CarlsonRdU.
func CarlsonRdPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return carlsonRdCore(v, s, r, true)
}

func carlsonRdCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore(namesXYZ, maxOf[T](3), v, s, r, strict,
		func() (T, error) { return CarlsonRd(v[0], v[1], v[2]) },
		func(a []float64) []float64 { return rdGrad(a[0], a[1], a[2]) }, nil, true, false)
}

// CarlsonRdU is CarlsonRd for Measured inputs, in the order x, y, z.
func CarlsonRdU[T Float](x, y, z Measured[T]) (Uncertain[T], error) {
	return uOne(carlsonRdCore[T], x, y, z)
}

// CarlsonRcPropagate is the Propagate form of CarlsonRcU.
func CarlsonRcPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return carlsonRcCore(v, s, r, true)
}

func carlsonRcCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore([]string{"x", "y"}, maxOf[T](2), v, s, r, strict,
		func() (T, error) { return CarlsonRc(v[0], v[1]) },
		func(a []float64) []float64 { return rcGrad(a[0], a[1]) }, nil, true, true)
}

// CarlsonRcU is CarlsonRc for Measured inputs, in the order x, y.
func CarlsonRcU[T Float](x, y Measured[T]) (Uncertain[T], error) {
	return uOne(carlsonRcCore[T], x, y)
}

// CarlsonRjPropagate is the Propagate form of CarlsonRjU.
func CarlsonRjPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return carlsonRjCore(v, s, r, true)
}

func carlsonRjCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore([]string{"x", "y", "z", "p"}, maxOf[T](4), v, s, r, strict,
		func() (T, error) { return CarlsonRj(v[0], v[1], v[2], v[3]) },
		func(a []float64) []float64 { return rjGrad(a[0], a[1], a[2], a[3]) }, nil, true, false)
}

// CarlsonRjU is CarlsonRj for Measured inputs, in the order x, y, z, p.
func CarlsonRjU[T Float](x, y, z, p Measured[T]) (Uncertain[T], error) {
	return uOne(carlsonRjCore[T], x, y, z, p)
}

// CarlsonRgPropagate is the Propagate form of CarlsonRgU.
func CarlsonRgPropagate[T Float](v, s []T, r [][]T) (Propagated[T], error) {
	return carlsonRgCore(v, s, r, true)
}

func carlsonRgCore[T Float](v, s []T, r [][]T, strict bool) (Propagated[T], error) {
	return completeCore(namesXYZ, maxOf[T](3), v, s, r, strict,
		func() (T, error) { return CarlsonRg(v[0], v[1], v[2]) },
		func(a []float64) []float64 { return rgGrad(a[0], a[1], a[2]) }, nil, true, false)
}

// CarlsonRgU is CarlsonRg for Measured inputs, in the order x, y, z.
func CarlsonRgU[T Float](x, y, z Measured[T]) (Uncertain[T], error) {
	return uOne(carlsonRgCore[T], x, y, z)
}
