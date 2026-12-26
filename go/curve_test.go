package ellipticmodular

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

// curveRows returns the rows of tests/data/curve.tsv (read in place) with the first column key.
func curveRows(t *testing.T, key string) [][]string {
	t.Helper()
	var rows [][]string
	for _, line := range strings.Split(string(repoFile(t, "tests/data/curve.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if f := strings.Split(line, "\t"); f[0] == key {
			rows = append(rows, f)
		}
	}
	return rows
}

func u64(t *testing.T, s string) uint64 {
	t.Helper()
	v, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func i64(t *testing.T, s string) int64 {
	t.Helper()
	v, err := strconv.ParseInt(s, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func f64(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func countOf(t *testing.T, a, b int64, p uint64) uint64 {
	t.Helper()
	c, err := NewCurveFp(a, b, p)
	if err != nil {
		t.Fatal(err)
	}
	n, err := c.PointCount(make([]uint64, PointCountWorkLen(p)))
	if err != nil {
		t.Fatal(err)
	}
	return n
}

// Given the curve rows, when the invariants are computed, then they equal the reference.
func TestCurveInvariants(t *testing.T) {
	for _, f := range curveRows(t, "curve") {
		c, err := NewCurve(i64(t, f[1]), i64(t, f[2]))
		if err != nil {
			t.Fatal(err)
		}
		if c.Discriminant().String() != f[3] {
			t.Errorf("%v: discriminant %v", f, c.Discriminant())
		}
		n, d, err := c.JInvariantFraction()
		if err != nil || n.String() != f[4] || d.String() != f[5] {
			t.Errorf("%v: j %v/%v %v", f, n, d, err)
		}
	}
	j, _ := func() (float64, error) { c, _ := NewCurve(-16, 16); return c.JInvariant() }()
	if math.Abs(j-110592.0/37.0) > 1e-9 {
		t.Errorf("j=%v", j)
	}
	if _, err := NewCurve(0, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NewCurve(0, 0): %v", err)
	}
	if _, err := NewCurve(math.MaxInt64, 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("overflow: %v", err)
	}
}

// Given the count rows, when both methods count, then each equals the brute-force count.
func TestCurvePointCounts(t *testing.T) {
	rows := curveRows(t, "count")
	if len(rows) < 2000 {
		t.Fatalf("rows=%d", len(rows))
	}
	for _, f := range rows {
		a, b, p, want := i64(t, f[1]), i64(t, f[2]), u64(t, f[3]), u64(t, f[4])
		c, err := NewCurveFp(a, b, p)
		if err != nil {
			t.Fatal(err)
		}
		if p <= 2000 && c.PointCountLegendre() != want {
			t.Errorf("%v: legendre %d", f, c.PointCountLegendre())
		}
		if p >= 101 {
			got, err := c.PointCountBSGS(make([]uint64, PointCountWorkLen(p)))
			if err != nil || got != want {
				t.Errorf("%v: bsgs %d %v", f, got, err)
			}
		}
	}
}

// Given the trace rows, when the count gives a_p, then it equals the reference trace.
func TestCurveTraces(t *testing.T) {
	for _, f := range curveRows(t, "trace") {
		a, b := int64(-16), int64(16)
		if f[1] != "37a1" {
			a, b = -13392, -1080432
		}
		p := u64(t, f[2])
		got, err := FrobeniusTrace(p, countOf(t, a, b, p))
		if err != nil || got != i64(t, f[3]) {
			t.Errorf("%v: %d %v", f, got, err)
		}
	}
}

// Given the large-prime rows, when the count is made, then it kills every given point.
func TestCurveLargePrimesAndGroupLaw(t *testing.T) {
	for _, f := range curveRows(t, "big") {
		a, b, p := i64(t, f[1]), i64(t, f[2]), u64(t, f[3])
		c, _ := NewCurveFp(a, b, p)
		n := countOf(t, a, b, p)
		for i := 4; i+1 < len(f); i += 2 {
			pt := Point{X: u64(t, f[i]), Y: u64(t, f[i+1])}
			if !c.IsOnCurve(pt) || c.ScalarMul(pt, n) != PointInfinity || c.ScalarMul(pt, n+1) == PointInfinity {
				t.Errorf("%v: point %v", f[:4], pt)
			}
		}
	}
	for _, f := range curveRows(t, "mul") {
		c, _ := NewCurveFp(i64(t, f[1]), i64(t, f[2]), u64(t, f[3]))
		pt := Point{X: u64(t, f[4]), Y: u64(t, f[5])}
		want := PointInfinity
		if f[7] != "inf" {
			want = Point{X: u64(t, f[7]), Y: u64(t, f[8])}
		}
		r := c.ScalarMul(pt, u64(t, f[6]))
		if r != want || !c.IsOnCurve(r) || c.Add(r, c.Neg(r)) != PointInfinity || c.Double(pt) != c.Add(pt, pt) {
			t.Errorf("%v: %v", f, r)
		}
	}
}

// Given the angle, Euler and L rows, when computed, then they match the reference.
func TestCurveSeries(t *testing.T) {
	for _, f := range curveRows(t, "angle") {
		got, err := SatoTateAngle(i64(t, f[1]), u64(t, f[2]))
		if err != nil || math.Abs(got-f64(t, f[3])) > 4e-16*3.2 {
			t.Errorf("%v: %v %v", f, got, err)
		}
	}
	for _, f := range curveRows(t, "euler") {
		got, err := EulerFactor(i64(t, f[1]), u64(t, f[2]), f[3] == "1", f64(t, f[4]))
		want := f64(t, f[5])
		if err != nil || math.Abs(got-want) > 1e-14*math.Abs(want) {
			t.Errorf("%v: %v %v", f, got, err)
		}
	}
	coefRows := curveRows(t, "coef11a1")
	want := make([]int64, 0, len(coefRows))
	for _, f := range coefRows {
		want = append(want, i64(t, f[2]))
	}
	ap := make([]int64, len(want))
	copy(ap, want)
	bad := make([]bool, len(want))
	bad[10] = true
	out := make([]int64, len(want))
	if err := LCoefficients(ap, bad, out); err != nil {
		t.Fatal(err)
	}
	for i := range want {
		if out[i] != want[i] {
			t.Fatalf("a_%d=%d, want %d", i+1, out[i], want[i])
		}
	}
	for _, f := range curveRows(t, "lseries") {
		s, w := f64(t, f[1]), f64(t, f[3])
		r, err := LSeries(want, s)
		if err != nil || math.Abs(r.Value-w) > 1e-15*math.Max(math.Abs(w), 1)*4 || math.IsInf(r.TailBound, 0) != (s <= 11.0/6.0) {
			t.Errorf("%v: %v %v", f, r, err)
		}
	}
	f := curveRows(t, "lvalue11a1")[0]
	root := int32(1)
	if i64(t, f[2]) == -1 {
		root = -1
	}
	r, err := LValueAt1(want, u64(t, f[1]), root)
	if err != nil || math.Abs(r.Value-f64(t, f[4])) > 1e-15 || r.TailBound >= 1e-15 {
		t.Errorf("L(E,1)=%v %v", r, err)
	}
}

// Given invalid inputs, when each function is called, then it returns the error category.
func TestCurveInvalidInputs(t *testing.T) {
	for _, p := range []uint64{3, 1 << 62, 15, 37} {
		if _, err := NewCurveFp(-16, 16, p); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("p=%d: %v", p, err)
		}
	}
	if IsPrime(1<<61) || !IsPrime(4611686018427387847) {
		t.Error("IsPrime")
	}
	c, _ := NewCurveFp(-16, 16, 10007)
	if _, err := c.PointCountBSGS(make([]uint64, 1)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short work: %v", err)
	}
	if _, err := FrobeniusTrace(5, 100); !errors.Is(err, ErrInvalidInput) {
		t.Error("FrobeniusTrace")
	}
	if _, err := SatoTateAngle(5, 5); !errors.Is(err, ErrInvalidInput) {
		t.Error("SatoTateAngle")
	}
	if _, err := EulerFactor(9, 5, true, 1); !errors.Is(err, ErrInvalidInput) {
		t.Error("EulerFactor")
	}
	if err := LCoefficients(make([]int64, 2), make([]bool, 4), make([]int64, 4)); !errors.Is(err, ErrInvalidInput) {
		t.Error("LCoefficients")
	}
	if _, err := LSeries([]int64{1}, 1.5); !errors.Is(err, ErrInvalidInput) {
		t.Error("LSeries")
	}
	if _, err := LValueAt1([]int64{1}, 11, 2); !errors.Is(err, ErrInvalidInput) {
		t.Error("LValueAt1")
	}
}

// ExampleFrobeniusTrace counts the points of y^2 = x^3 - 16x + 16 over F_5 and gives a_5.
func ExampleFrobeniusTrace() {
	c, _ := NewCurveFp(-16, 16, 5)
	n, _ := c.PointCount(nil)
	a, _ := FrobeniusTrace(5, n)
	fmt.Println(n, a)
	// Output: 8 -2
}
