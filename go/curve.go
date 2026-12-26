package ellipticmodular

import (
	"math"
	"math/big"
	"math/bits"
	"sort"
)

// Elliptic curves y^2 = x^3 + A x + B: exact invariants, the group law over a prime field,
// point counts, Frobenius traces and L-series sums. The code is not constant time: do not use
// it for cryptography.

func curveInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// fitsI128 tells whether v is a signed 128-bit value.
func fitsI128(v *big.Int) bool { return v.BitLen() <= 127 }

// Curve is the curve y^2 = x^3 + A x + B over the rationals with integer A and B.
type Curve struct {
	a, b int64
	sum  *big.Int // 4 A^3 + 27 B^2
}

// NewCurve makes the curve y^2 = x^3 + a x + b. It returns InvalidInputError when
// 4 a^3 + 27 b^2 is 0 and NoValueError when a product does not fit in 128 bits.
func NewCurve(a, b int64) (Curve, error) {
	ba, bb := big.NewInt(a), big.NewInt(b)
	a3 := new(big.Int).Mul(ba, ba)
	a3.Mul(a3, ba)
	a3.Mul(a3, big.NewInt(4))
	b2 := new(big.Int).Mul(bb, bb)
	b2.Mul(b2, big.NewInt(27))
	if !fitsI128(a3) || !fitsI128(b2) {
		return Curve{}, &NoValueError{Reason: "4 a^3 + 27 b^2 does not fit in i128"}
	}
	sum := new(big.Int).Add(a3, b2)
	if !fitsI128(sum) || !fitsI128(new(big.Int).Mul(sum, big.NewInt(16))) {
		return Curve{}, &NoValueError{Reason: "4 a^3 + 27 b^2 does not fit in i128"}
	}
	if sum.Sign() == 0 {
		return Curve{}, curveInvalid("a, b", "the discriminant is 0")
	}
	return Curve{a: a, b: b, sum: sum}, nil
}

// Discriminant returns -16 (4 A^3 + 27 B^2), exact.
func (c Curve) Discriminant() *big.Int {
	return new(big.Int).Mul(c.sum, big.NewInt(-16))
}

// Coefficients returns (A, B).
func (c Curve) Coefficients() (int64, int64) { return c.a, c.b }

// JInvariantFraction returns the j-invariant 1728 * 4 A^3 / (4 A^3 + 27 B^2) as a reduced
// fraction with a positive denominator. It returns NoValueError when 6912 A^3 does not fit in
// 128 bits.
func (c Curve) JInvariantFraction() (num, den *big.Int, err error) {
	ba := big.NewInt(c.a)
	n := new(big.Int).Mul(ba, ba)
	n.Mul(n, ba)
	n.Mul(n, big.NewInt(6912))
	if !fitsI128(n) {
		return nil, nil, &NoValueError{Reason: "1728 * 4 A^3 does not fit in i128"}
	}
	d := new(big.Int).Set(c.sum)
	g := new(big.Int).GCD(nil, nil, new(big.Int).Abs(n), new(big.Int).Abs(d))
	if g.Sign() != 0 {
		n.Quo(n, g)
		d.Quo(d, g)
	}
	if d.Sign() < 0 {
		n.Neg(n)
		d.Neg(d)
	}
	return n, d, nil
}

// JInvariant returns the j-invariant as float64.
func (c Curve) JInvariant() (float64, error) {
	n, d, err := c.JInvariantFraction()
	if err != nil {
		return 0, err
	}
	fn, _ := new(big.Float).SetInt(n).Float64()
	fd, _ := new(big.Float).SetInt(d).Float64()
	return fn / fd, nil
}

func addMod(a, b, p uint64) uint64 {
	s := a + b
	if s >= p {
		return s - p
	}
	return s
}

func subMod(a, b, p uint64) uint64 {
	if a >= b {
		return a - b
	}
	return a + p - b
}

func mulMod(a, b, p uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, r := bits.Div64(hi%p, lo, p)
	return r
}

func powMod(a, e, p uint64) uint64 {
	base := a % p
	acc := 1 % p
	for e > 0 {
		if e&1 == 1 {
			acc = mulMod(acc, base, p)
		}
		base = mulMod(base, base, p)
		e >>= 1
	}
	return acc
}

func invMod(a, p uint64) uint64 { return powMod(a, p-2, p) }

func legendre(a, p uint64) int64 {
	switch powMod(a%p, (p-1)/2, p) {
	case 0:
		return 0
	case 1:
		return 1
	}
	return -1
}

// sqrtMod returns a square root of a modulo the odd prime p (Tonelli and Shanks).
func sqrtMod(a, p uint64) (uint64, bool) {
	a %= p
	if a == 0 {
		return 0, true
	}
	if legendre(a, p) != 1 {
		return 0, false
	}
	q, s := p-1, uint32(0)
	for q%2 == 0 {
		q /= 2
		s++
	}
	z := uint64(2)
	for legendre(z, p) != -1 {
		z++
	}
	m, c := s, powMod(z, q, p)
	t, r := powMod(a, q, p), powMod(a, (q+1)/2, p)
	for t != 1 {
		var i uint32
		t2 := t
		for t2 != 1 {
			t2 = mulMod(t2, t2, p)
			i++
			if i >= m {
				return 0, false
			}
		}
		b := c
		for j := uint32(0); j < m-i-1; j++ {
			b = mulMod(b, b, p)
		}
		m = i
		c = mulMod(b, b, p)
		t = mulMod(t, c, p)
		r = mulMod(r, b, p)
	}
	return r, true
}

func isqrt(n uint64) uint64 {
	var r uint64
	bit := uint64(1) << 62
	for bit > n {
		bit >>= 2
	}
	for bit != 0 {
		if n >= r+bit {
			n -= r + bit
			r = (r >> 1) + bit
		} else {
			r >>= 1
		}
		bit >>= 2
	}
	return r
}

// IsPrime tells whether n is prime (Miller and Rabin with 12 fixed bases; exact for every uint64).
func IsPrime(n uint64) bool {
	bases := [12]uint64{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37}
	if n < 2 {
		return false
	}
	for _, q := range bases {
		if n == q {
			return true
		}
		if n%q == 0 {
			return false
		}
	}
	d, s := n-1, 0
	for d%2 == 0 {
		d /= 2
		s++
	}
outer:
	for _, a := range bases {
		x := powMod(a, d, n)
		if x == 1 || x == n-1 {
			continue
		}
		for i := 1; i < s; i++ {
			x = mulMod(x, x, n)
			if x == n-1 {
				continue outer
			}
		}
		return false
	}
	return true
}

// Point is a point of a curve over F_p: the point at infinity or (X, Y) with X, Y in 0..p.
type Point struct {
	X, Y     uint64
	Infinite bool
}

// PointInfinity is the neutral element.
var PointInfinity = Point{Infinite: true}

// CurveFp is the curve y^2 = x^3 + A x + B over F_p for a prime 5 <= p < 2^62.
type CurveFp struct{ a, b, p uint64 }

func reduceMod(v int64, p uint64) uint64 {
	r := new(big.Int).Mod(big.NewInt(v), new(big.Int).SetUint64(p))
	return r.Uint64()
}

// NewCurveFp makes the curve with A = a mod p, B = b mod p. It returns InvalidInputError when
// p is outside 5 <= p < 2^62, p is not prime, or the curve is singular modulo p.
func NewCurveFp(a, b int64, p uint64) (CurveFp, error) {
	if p < 5 || p >= 1<<62 {
		return CurveFp{}, curveInvalid("p", "must satisfy 5 <= p < 2^62")
	}
	if !IsPrime(p) {
		return CurveFp{}, curveInvalid("p", "must be prime")
	}
	ra, rb := reduceMod(a, p), reduceMod(b, p)
	a3 := mulMod(mulMod(ra, ra, p), ra, p)
	d := addMod(mulMod(4, a3, p), mulMod(27, mulMod(rb, rb, p), p), p)
	if d == 0 {
		return CurveFp{}, curveInvalid("a, b", "singular modulo p (bad prime)")
	}
	return CurveFp{a: ra, b: rb, p: p}, nil
}

// Modulus returns the prime p.
func (c CurveFp) Modulus() uint64 { return c.p }

func (c CurveFp) rhs(x uint64) uint64 {
	x2 := mulMod(x, x, c.p)
	t := addMod(x2, c.a, c.p)
	return addMod(mulMod(t, x, c.p), c.b, c.p)
}

// IsOnCurve tells whether pt is on the curve (infinity is; coordinates must be below p).
func (c CurveFp) IsOnCurve(pt Point) bool {
	if pt.Infinite {
		return true
	}
	return pt.X < c.p && pt.Y < c.p && mulMod(pt.Y, pt.Y, c.p) == c.rhs(pt.X)
}

// Neg returns -pt.
func (c CurveFp) Neg(pt Point) Point {
	if pt.Infinite {
		return pt
	}
	return Point{X: pt.X, Y: subMod(0, pt.Y, c.p)}
}

// Add returns p1 + p2 (chord and tangent). Both points must be on the curve; this is not checked.
func (c CurveFp) Add(p1, p2 Point) Point {
	p := c.p
	if p1.Infinite {
		return p2
	}
	if p2.Infinite {
		return p1
	}
	if p1.X == p2.X {
		if addMod(p1.Y, p2.Y, p) == 0 {
			return PointInfinity
		}
		return c.Double(p1)
	}
	l := mulMod(subMod(p2.Y, p1.Y, p), invMod(subMod(p2.X, p1.X, p), p), p)
	x3 := subMod(subMod(mulMod(l, l, p), p1.X, p), p2.X, p)
	y3 := subMod(mulMod(l, subMod(p1.X, x3, p), p), p1.Y, p)
	return Point{X: x3, Y: y3}
}

// Double returns 2 pt. The point must be on the curve; this is not checked.
func (c CurveFp) Double(pt Point) Point {
	p := c.p
	if pt.Infinite || pt.Y == 0 {
		return PointInfinity
	}
	x2 := mulMod(pt.X, pt.X, p)
	top := addMod(mulMod(3, x2, p), c.a, p)
	l := mulMod(top, invMod(mulMod(2, pt.Y, p), p), p)
	x3 := subMod(mulMod(l, l, p), mulMod(2, pt.X, p), p)
	y3 := subMod(mulMod(l, subMod(pt.X, x3, p), p), pt.Y, p)
	return Point{X: x3, Y: y3}
}

// ScalarMul returns k pt by double and add. k = 0 gives infinity.
func (c CurveFp) ScalarMul(pt Point, k uint64) Point {
	acc := PointInfinity
	base := pt
	for ; k > 0; k >>= 1 {
		if k&1 == 1 {
			acc = c.Add(acc, base)
		}
		base = c.Double(base)
	}
	return acc
}

const (
	legendreMax = 4096
	countSeed   = 0x9E3779B97F4A7C15
	countCap    = 32
	countTries  = 200
)

func countPlan(p uint64) (width, m uint64) {
	r := isqrt(p) + 1
	width = 4*r + 1
	return width, isqrt(width)/2 + 1
}

// PointCountWorkLen returns the length of the work slice that PointCountBSGS needs for the prime p.
func PointCountWorkLen(p uint64) int {
	_, m := countPlan(p)
	return int(m) //nolint:gosec // m <= 2^16 + 1 for every uint64 p
}

func splitmix(state *uint64) uint64 {
	*state += countSeed
	z := *state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func (c CurveFp) randomPoint(state *uint64) Point {
	for {
		x := splitmix(state) % c.p
		r := c.rhs(x)
		if legendre(r, c.p) == 1 {
			if y, ok := sqrtMod(r, c.p); ok {
				return Point{X: x, Y: y}
			}
		}
	}
}

func (c CurveFp) twist() CurveFp {
	d := uint64(2)
	for legendre(d, c.p) != -1 {
		d++
	}
	d2 := mulMod(d, d, c.p)
	return CurveFp{a: mulMod(c.a, d2, c.p), b: mulMod(c.b, mulMod(d2, d, c.p), c.p), p: c.p}
}

// PointCountLegendre returns the number of points with infinity, as p + 1 plus the sum of the
// Legendre symbols of x^3 + A x + B. It takes about p log p steps.
func (c CurveFp) PointCountLegendre() uint64 {
	total := c.p + 1
	for x := uint64(0); x < c.p; x++ {
		switch legendre(c.rhs(x), c.p) {
		case 1:
			total++
		case -1:
			total--
		}
	}
	return total
}

// PointCount returns the number of points with infinity: PointCountLegendre for p <= 4096,
// else PointCountBSGS (work needs PointCountWorkLen(p) values then).
func (c CurveFp) PointCount(work []uint64) (uint64, error) {
	if c.p <= legendreMax {
		return c.PointCountLegendre(), nil
	}
	return c.PointCountBSGS(work)
}

// PointCountBSGS counts the points by baby steps and giant steps in the Hasse interval with
// random points from a fixed seed. It returns InvalidInputError when work is too short and
// NoConvergenceError when 200 points leave more than one candidate. It works for p >= 101.
func (c CurveFp) PointCountBSGS(work []uint64) (uint64, error) {
	p := c.p
	width, m := countPlan(p)
	if uint64(len(work)) < m {
		return 0, curveInvalid("work", "shorter than the baby-step length of the prime")
	}
	table := work[:m]
	span := 2 * (isqrt(p) + 1)
	lo := uint64(1)
	if p+1 > span && p+1-span > 1 {
		lo = p + 1 - span
	}
	state := uint64(countSeed) ^ p
	var cands [countCap]uint64
	n := 0
	for i := 0; i < countTries; i++ {
		pt := c.randomPoint(&state)
		if k, ok := c.candidates(pt, lo, width, m, table, &cands); ok {
			n = k
			break
		}
	}
	tw := c.twist()
	for i := 0; i < countTries; i++ {
		if n == 1 {
			return cands[0], nil
		}
		if n == 0 {
			break
		}
		onTwist := i%2 == 1
		curve := c
		if onTwist {
			curve = tw
		}
		pt := curve.randomPoint(&state)
		kept := 0
		for j := 0; j < n; j++ {
			cj := cands[j]
			order := cj
			if onTwist {
				order = 2*p + 2 - cj
			}
			if curve.ScalarMul(pt, order) == PointInfinity {
				cands[kept] = cj
				kept++
			}
		}
		n = kept
	}
	return 0, &NoConvergenceError{Reason: "the candidate list did not shrink to one value"}
}

func (c CurveFp) candidates(pt Point, lo, width, m uint64, table []uint64, out *[countCap]uint64) (int, bool) {
	s := pt
	for i := range table {
		if s.Infinite {
			return 0, false
		}
		table[i] = s.X
		s = c.Add(s, pt)
	}
	sort.Slice(table, func(i, j int) bool { return table[i] < table[j] })
	for i := 1; i < len(table); i++ {
		if table[i-1] == table[i] {
			return 0, false
		}
	}
	step := 2*m + 1
	giant := c.ScalarMul(pt, step)
	if giant.Infinite {
		return 0, false
	}
	base := lo + m
	r := c.ScalarMul(pt, base)
	count := 0
	for it := (width + step - 1) / step; it > 0; it-- {
		var found uint64
		ok := false
		if r.Infinite {
			found, ok = base, true
		} else if i := sort.Search(len(table), func(i int) bool { return table[i] >= r.X }); i < len(table) && table[i] == r.X {
			found, ok = c.matchBaby(pt, r, m, base)
		}
		if ok {
			if count >= countCap {
				return 0, false
			}
			out[count] = found
			count++
		}
		base += step
		r = c.Add(r, giant)
	}
	return count, true
}

func (c CurveFp) matchBaby(pt, r Point, m, base uint64) (uint64, bool) {
	s := pt
	for j := uint64(1); j <= m; j++ {
		if s == r {
			if base < j {
				return 0, false
			}
			return base - j, true
		}
		if c.Neg(s) == r {
			return base + j, true
		}
		s = c.Add(s, pt)
	}
	return 0, false
}

func hasseOK(aP int64, p uint64) bool {
	v := new(big.Int).Mul(big.NewInt(aP), big.NewInt(aP))
	return v.Cmp(new(big.Int).Mul(new(big.Int).SetUint64(p), big.NewInt(4))) <= 0
}

// FrobeniusTrace returns a_p = p + 1 - count. It returns InvalidInputError when p < 2, p >= 2^62
// or |a_p| > 2 sqrt(p).
func FrobeniusTrace(p, count uint64) (int64, error) {
	if p < 2 || p >= 1<<62 {
		return 0, curveInvalid("p", "must satisfy 2 <= p < 2^62")
	}
	a := new(big.Int).SetUint64(p)
	a.Add(a, big.NewInt(1))
	a.Sub(a, new(big.Int).SetUint64(count))
	if !a.IsInt64() || !hasseOK(a.Int64(), p) {
		return 0, curveInvalid("count", "outside the Hasse interval")
	}
	return a.Int64(), nil
}

// SatoTateAngle returns theta = arccos(a_p / (2 sqrt p)) in radians, in [0, pi].
func SatoTateAngle(aP int64, p uint64) (float64, error) {
	if p < 2 {
		return 0, curveInvalid("p", "must be at least 2")
	}
	if !hasseOK(aP, p) {
		return 0, curveInvalid("a_p", "must satisfy |a_p| <= 2 sqrt(p)")
	}
	x := float64(aP) / (2 * math.Sqrt(float64(p)))
	return math.Acos(math.Max(-1, math.Min(1, x))), nil
}

// EulerFactor returns 1 / (1 - a_p p^-s + p^(1 - 2 s)) at a good prime; at a bad prime (good =
// false) the last term is left out. s is real.
func EulerFactor(aP int64, p uint64, good bool, s float64) (float64, error) {
	if p < 2 {
		return 0, curveInvalid("p", "must be at least 2")
	}
	if math.IsNaN(s) || math.IsInf(s, 0) {
		return 0, curveInvalid("s", "must be finite")
	}
	if good && !hasseOK(aP, p) {
		return 0, curveInvalid("a_p", "must satisfy |a_p| <= 2 sqrt(p)")
	}
	lp := math.Log(float64(p))
	t := float64(aP) * math.Exp(-s*lp)
	q := 0.0
	if good {
		q = math.Exp((1 - 2*s) * lp)
	}
	den := 1 - t + q
	v := 1 / den
	if den == 0 || math.IsInf(v, 0) || math.IsNaN(v) {
		return 0, &NoValueError{Reason: "the Euler factor is not a finite number"}
	}
	return v, nil
}

func leastFactor(n int) int {
	q := 2
	for q*q <= n {
		if n%q == 0 {
			return q
		}
		q++
	}
	return n
}

func mulOK(a, b int64) (int64, bool) {
	if a == 0 || b == 0 {
		return 0, true
	}
	r := a * b
	if r/b != a || (a == -1 && b == math.MinInt64) || (b == -1 && a == math.MinInt64) {
		return 0, false
	}
	return r, true
}

func primePowerCoeff(q, pk, e int, ap []int64, bad []bool, out []int64) (int64, error) {
	over := &NoValueError{Reason: "a coefficient does not fit in i64"}
	aq, isBad := ap[q-1], bad[q-1]
	if isBad && (aq > 1 || aq < -1) {
		return 0, curveInvalid("ap", "a_p of a bad prime must be -1, 0 or 1")
	}
	if !isBad && !hasseOK(aq, uint64(q)) { //nolint:gosec // q is a prime factor >= 2
		return 0, curveInvalid("a_p", "must satisfy |a_p| <= 2 sqrt(p)")
	}
	if e == 1 {
		return aq, nil
	}
	var second int64
	if !isBad {
		v, ok := mulOK(int64(q), out[pk/q/q-1])
		if !ok {
			return 0, over
		}
		second = v
	}
	first, ok := mulOK(aq, out[pk/q-1])
	if !ok {
		return 0, over
	}
	value := first - second
	if (second > 0 && value > first) || (second < 0 && value < first) {
		return 0, over
	}
	return value, nil
}

// LCoefficients writes a_1 .. a_M of the L-series into out, from the a_p of the caller. Index i
// stands for n = i + 1. ap[p-1] is a_p for each prime p <= M; bad[p-1] is true at a bad prime.
func LCoefficients(ap []int64, bad []bool, out []int64) error {
	n := len(out)
	if len(ap) < n || len(bad) < n {
		return curveInvalid("ap", "ap and bad must be as long as out")
	}
	over := &NoValueError{Reason: "a coefficient does not fit in i64"}
	for k := 1; k <= n; k++ {
		if k == 1 {
			out[0] = 1
			continue
		}
		q := leastFactor(k)
		pk, e, rest := 1, 0, k
		for rest%q == 0 {
			rest /= q
			pk *= q
			e++
		}
		if rest > 1 {
			v, ok := mulOK(out[pk-1], out[rest-1])
			if !ok {
				return over
			}
			out[k-1] = v
			continue
		}
		v, err := primePowerCoeff(q, pk, e, ap, bad, out)
		if err != nil {
			return err
		}
		out[k-1] = v
	}
	return nil
}

// LValue is a partial sum with a bound of the rest; TailBound is +Inf when no bound is known.
type LValue struct {
	Value, TailBound float64
}

// LSeries returns the partial sum of a_n n^-s for n <= len(coeffs), with a bound of the rest,
// for real s > 3/2.
func LSeries(coeffs []int64, s float64) (LValue, error) {
	if len(coeffs) == 0 {
		return LValue{}, curveInvalid("coeffs", "must not be empty")
	}
	if math.IsNaN(s) || math.IsInf(s, 0) || s <= 1.5 {
		return LValue{}, curveInvalid("s", "must be a real number above 3/2")
	}
	total, k := 0.0, 0.0
	for _, a := range coeffs {
		k++
		total += float64(float64(a) * math.Exp(-s*math.Log(k)))
	}
	tail := math.Inf(1)
	if s > 11.0/6.0 {
		tail = 1.54 * math.Exp((11.0/6.0-s)*math.Log(k)) / (s - 11.0/6.0)
	}
	return LValue{Value: total, TailBound: tail}, nil
}

// LValueAt1 returns L(E, 1) = (1 + w) sum a_n / n exp(-2 pi n / sqrt N) for the conductor N and the
// root number w (1 or -1), with a bound of the rest.
func LValueAt1(coeffs []int64, conductor uint64, rootNumber int32) (LValue, error) {
	if len(coeffs) == 0 {
		return LValue{}, curveInvalid("coeffs", "must not be empty")
	}
	if conductor == 0 || conductor > 1<<53 {
		return LValue{}, curveInvalid("conductor", "must satisfy 1 <= N <= 2^53")
	}
	if rootNumber != 1 && rootNumber != -1 {
		return LValue{}, curveInvalid("root_number", "must be 1 or -1")
	}
	c := 2 * math.Pi / math.Sqrt(float64(conductor))
	total, n := 0.0, 0.0
	for _, a := range coeffs {
		n++
		total += float64(float64(a) / n * math.Exp(-c*n))
	}
	w := float64(rootNumber)
	tail := 2 * math.Exp(-c*(n+1)) / (1 - math.Exp(-c))
	return LValue{Value: (1 + w) * total, TailBound: (1 + w) * tail}, nil
}
