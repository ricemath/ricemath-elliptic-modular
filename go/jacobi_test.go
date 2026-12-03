package ellipticmodular

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-elliptic-modular-rust/go/internal/fixture"
)

// Given the unchanged oracle tables, when Jacobi functions run, then O/X bounds and errors hold.
func TestJacobiSnCnDnAmReplay(t *testing.T) {
	jacobiReplay[float64](t)
	jacobiReplay[float32](t)
}

func jacobiReplay[T Float](t *testing.T) {
	for i, tc := range []struct {
		name string
		f    func(T, T) (T, error)
	}{
		{"jacobi_sn", JacobiSn[T]},
		{"jacobi_cn", JacobiCn[T]},
		{"jacobi_dn", JacobiDn[T]},
		{"jacobi_am", JacobiAm[T]},
	} {
		r := replayReal(t, tc.name, tc.f)
		want := 128
		if is32[T]() {
			want = 113
		}
		if i == 0 || i == 3 {
			if is32[T]() {
				want += 2
			} else {
				want++
			}
		}
		if r.Rows != want || r.ErrorRows != 5 {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
	// Replay the triple through each scalar's rows, preserving its own oracle bounds.
	for i, name := range []string{"jacobi_sn", "jacobi_cn", "jacobi_dn"} {
		replayReal(t, name, func(u, m T) (T, error) {
			s, c, d, e := JacobiSnCnDn(u, m)
			return [3]T{s, c, d}[i], e
		})
	}
}

func TestJacobiArcsnArccnArcdnEpsilonZetaReplay(t *testing.T) {
	jacobiInverseReplay[float64](t)
	jacobiInverseReplay[float32](t)
}

func jacobiInverseReplay[T Float](t *testing.T) {
	cases := map[string]func([]T) (T, error){
		"jacobi_arcsn":   func(a []T) (T, error) { return JacobiArcsn(a[0], a[1]) },
		"jacobi_arccn":   func(a []T) (T, error) { return JacobiArccn(a[0], a[1]) },
		"jacobi_arcdn":   func(a []T) (T, error) { return JacobiArcdn(a[0], a[1]) },
		"jacobi_epsilon": func(a []T) (T, error) { return JacobiEpsilon(a[0], a[1]) },
		"jacobi_zeta":    func(a []T) (T, error) { return JacobiZeta(a[0], a[1]) },
	}
	counts := map[string]int{}
	for name, f := range cases {
		cases[name] = func(a []T) (T, error) {
			v, e := f(a)
			if e == nil {
				counts[name]++
			}
			return v, e
		}
	}
	r := replayData(t, "jacobi_inverse", 2, cases)
	for name, n := range counts {
		if n < 10 {
			t.Errorf("%s has only %d value rows", name, n)
		}
	}
	wantErrors := 9
	if is32[T]() {
		wantErrors = 12
	}
	if r.Rows != 70 || r.ErrorRows != wantErrors {
		t.Errorf("inverse: %+v", r)
	}
}

func TestJacobiSnCnDnAnyMReplay(t *testing.T) {
	jacobiAnyReplay[float64](t)
	jacobiAnyReplay[float32](t)
}

func jacobiAnyReplay[T Float](t *testing.T) {
	path := fixturePath[T]("data", "jacobi_any_m")
	table, e := fixture.Read(path)
	if e != nil {
		t.Fatal(e)
	}
	r := replayReport{}
	var failures []string
	for _, row := range table.Rows {
		u, m := arg[T](row[1]), arg[T](row[2])
		s, c, d, err := JacobiSnCnDnAnyM(u, m)
		parts := [3]T{s, c, d}
		for i, f := range []func(T, T) (T, error){JacobiSnAnyM[T], JacobiCnAnyM[T], JacobiDnAnyM[T]} {
			y, pe := f(u, m)
			if row[12] == "-" {
				if pe != nil || y != parts[i] {
					t.Errorf("parts: %v: %g %v", row, y, pe)
				}
			} else if !sameError(pe, errorOf(row[12])) {
				t.Errorf("parts: %v: %v", row, pe)
			}
			j := 3 + 3*i
			checkRow(path+" "+row[1]+" "+row[2], arg[float64](row[j]), 0, arg[float64](row[j+1]), arg[float64](row[j+2]), "-", row[12], float64(parts[i]), 0, err, eps[T](), &r, &failures)
		}
	}
	finish(t, path, failures)
	t.Logf("%s: %+v (three components per row)", path, r)
	if r.Rows != 84 || r.ErrorRows != 12 {
		t.Errorf("any m: %+v", r)
	}
}

func jacobiClose[T Float](t *testing.T, a, b, k T) {
	t.Helper()
	if !within(float64(abs(a-b)), float64(k*epsilon[T]()*(1+abs(b)))) {
		t.Errorf("%g != %g (k=%g)", a, b, k)
	}
}

func TestJacobiIdentitiesTripleAmplitude(t *testing.T) {
	jacobiProperties[float64](t)
	jacobiProperties[float32](t)
}

func jacobiProperties[T Float](t *testing.T) {
	val := func(v T, e error) T { return mustValue(t, v, e) }
	for _, u := range []T{0.3, 2, 7.5, -4} {
		for _, m := range []T{0, 0.2, 0.7, 0.99, 1} {
			s, c, d, e := JacobiSnCnDn(u, m)
			if e != nil {
				t.Fatal(e)
			}
			if s != val(JacobiSn(u, m)) || c != val(JacobiCn(u, m)) || d != val(JacobiDn(u, m)) {
				t.Fatal("triple differs")
			}
			if abs(T(s*s)+T(c*c)-1) > 8*epsilon[T]() || abs(T(d*d)+T(m*s*s)-1) > 8*epsilon[T]() {
				t.Errorf("identities u=%g m=%g", u, m)
			}
			am := val(JacobiAm(u, m))
			if val(JacobiAm(-u, m)) != -am || sin(am) != s {
				t.Errorf("am parity/sine u=%g m=%g", u, m)
			}
		}
	}
	for _, m := range []T{0.1, 0.5, 0.9} {
		k := val(Ellipk(m))
		if abs(val(JacobiSn(k, m))-1) > 16*epsilon[T]() {
			t.Errorf("sn(K), m=%g", m)
		}
		for _, u := range []T{0.3, 2} {
			a := val(JacobiAm(u, m))
			b := val(JacobiAm(u+2*k, m))
			if !(abs(b-(a+T(math.Pi))) <= 64*epsilon[T]()*(1+abs(u)+k)) {
				t.Errorf("am advance u=%g m=%g", u, m)
			}
		}
	}
}

func TestJacobiSnCnDnAnyMProperties(t *testing.T) {
	jacobiAnyProperties[float64](t)
	jacobiAnyProperties[float32](t)
}

func jacobiAnyProperties[T Float](t *testing.T) {
	for _, m := range []T{-1e6, -5, -0.5, 0, 1e-8, 0.5, 0.99, 1, 2, 10} {
		for _, u := range []T{0, 0.3, 2, 7.5, 40} {
			s, c, d, e := JacobiSnCnDnAnyM(u, m)
			if e != nil {
				t.Fatal(e)
			}
			ns, nc, nd, e := JacobiSnCnDnAnyM(-u, m)
			if e != nil || ns != -s || nc != c || nd != d {
				t.Errorf("parity u=%g m=%g: %v", u, m, e)
			}
			if m >= 0 && m <= 1 {
				a, b, v, e := JacobiSnCnDn(u, m)
				if e != nil || a != s || b != c || v != d {
					t.Fatal("any m differs on [0,1]")
				}
			}
			if m == -5 || m == -0.5 || m == 2 || m == 10 {
				tol := 16 * epsilon[T]() * (1 + abs(m))
				if abs(T(s*s)+T(c*c)-1) > tol || abs(T(d*d)+T(m*s*s)-1) > tol {
					t.Errorf("identities u=%g m=%g", u, m)
				}
			}
		}
	}
}

func TestJacobiArcsnArccnArcdnDefiningProperties(t *testing.T) {
	jacobiInverseProperties[float64](t)
	jacobiInverseProperties[float32](t)
}

func jacobiInverseProperties[T Float](t *testing.T) {
	val := func(v T, e error) T { return mustValue(t, v, e) }
	checkClose := func(a, b T) { jacobiClose(t, a, b, 256) }
	for _, m := range []T{0, 0.3, 0.9} {
		k, e := val(Ellipk(m)), val(Ellipe(m))
		checkClose(val(JacobiArcsn(T(1), m)), k)
		checkClose(val(JacobiArcsn(T(-1), m)), -k)
		checkClose(val(JacobiArccn(T(-1), m)), 2*k)
		checkClose(val(JacobiArccn(T(1), m)), 0)
		checkClose(val(JacobiArcsn(T(0), m)), 0)
		if m > 0 {
			checkClose(val(JacobiArcdn(sqrt(1-m), m)), k)
			checkClose(val(JacobiArcdn(T(1), m)), 0)
		}
		checkClose(val(JacobiZeta(k, m)), 0)
		checkClose(val(JacobiEpsilon(k, m)), e)
		for _, u := range []T{0.2, 1.1, 2.5, 7} {
			checkClose(val(JacobiEpsilon(-u, m)), -val(JacobiEpsilon(u, m)))
			checkClose(val(JacobiZeta(-u, m)), -val(JacobiZeta(u, m)))
			checkClose(val(JacobiZeta(u+2*k, m)), val(JacobiZeta(u, m)))
		}
		for _, x := range []T{-0.7, 0.2, 0.9} {
			checkClose(val(JacobiSn(val(JacobiArcsn(x, m)), m)), x)
			checkClose(val(JacobiCn(val(JacobiArccn(x, m)), m)), x)
		}
		if m > 0 {
			x := (1 + sqrt(1-m)) / 2
			checkClose(val(JacobiDn(val(JacobiArcdn(x, m)), m)), x)
		}
	}
}

// Given invalid arguments, when checked, then errors.As exposes Rust's first failing input.
func TestJacobiSnCnDnRejectsBadInputs(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, tc := range []struct {
		u, m float64
		name string
	}{
		{0.5, 1.5, "m"}, {nan, 0.5, "u"}, {inf, 0.5, "u"}, {nan, -1, "m"}, {nan, nan, "m"}, {0, -1, "m"}, {0, inf, "m"},
	} {
		_, _, _, e := JacobiSnCnDn(tc.u, tc.m)
		var got *InvalidInputError
		if !errors.As(e, &got) || got.Name != tc.name {
			t.Errorf("%+v: %v", tc, e)
		}
	}
	for _, tc := range []struct {
		f    func(float64, float64) (float64, error)
		x, m float64
		name string
	}{
		{JacobiArcsn[float64], 2, nan, "x"},
		{JacobiArccn[float64], 2, nan, "x"},
		{JacobiArcdn[float64], nan, -1, "x"},
		{JacobiArcdn[float64], 2, -1, "m"},
		{JacobiArcdn[float64], 1, 0, "m"},
		{JacobiArcdn[float64], 0, 0.5, "x"},
	} {
		_, e := tc.f(tc.x, tc.m)
		var got *InvalidInputError
		if !errors.As(e, &got) || got.Name != tc.name {
			t.Errorf("x=%g m=%g: %v", tc.x, tc.m, e)
		}
	}
}
