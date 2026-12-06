package ellipticmodular

import (
	"errors"
	"math"
	"testing"
)

var (
	jcZs = [][2]float64{{0.3, 0.2}, {1.5, -1}, {-2.2, 0.7}}
	jcMs = []float64{0, 0.3, 0.7, 1}
)

// Given the fixture rows of the three functions, when replayed in both types, then 131 rows (4 errors) pass.
func TestJacobiComplexReplay(t *testing.T) {
	replayJacobiComplex[float64](t)
	replayJacobiComplex[float32](t)
}

func replayJacobiComplex[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(Complex[T], T) (Complex[T], error)
	}{
		{"jacobi_sn_complex", JacobiSnComplex[T]},
		{"jacobi_cn_complex", JacobiCnComplex[T]},
		{"jacobi_dn_complex", JacobiDnComplex[T]},
	} {
		r := replayComplexValues(t, tc.name, func(z, m Complex[T]) (Complex[T], error) { return tc.f(z, m.Re) })
		if r.Rows != 131 || r.ErrorRows != 4 {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
}

// Given points and parameters, when the triple is computed, then sn²+cn²=1 and dn²+m sn²=1 within the bound.
func TestJacobiComplexIdentities(t *testing.T) {
	for _, z := range jcZs {
		for _, m := range jcMs {
			sn, cn, dn, err := JacobiSnCnDnComplex(NewComplex(z[0], z[1]), m)
			if err != nil {
				t.Fatal(err)
			}
			bound := 64 * 0x1p-52 * (1 + math.Pow(sn.Abs(), 2))
			a := sn.Mul(sn).Add(cn.Mul(cn)).Sub(ComplexOne[float64]()).Abs()
			b := dn.Mul(dn).Add(sn.Mul(sn).Scale(m)).Sub(ComplexOne[float64]()).Abs()
			if a > bound || b > bound {
				t.Errorf("z=%v m=%v: %g %g > %g", z, m, a, b, bound)
			}
		}
	}
}

// Given a real z, when the complex functions run, then they equal the real functions; conjugation and the triple agree bit for bit.
func TestJacobiComplexRealAxisConjugateTriple(t *testing.T) {
	for _, m := range jcMs {
		for _, x := range []float64{0.3, -2.2} {
			s, c, d, err := JacobiSnCnDn(x, m)
			if err != nil {
				t.Fatal(err)
			}
			z := NewComplex(x, 0)
			for i, got := range [3]func(Complex[float64], float64) (Complex[float64], error){JacobiSnComplex[float64], JacobiCnComplex[float64], JacobiDnComplex[float64]} {
				v, err := got(z, m)
				if want := ComplexFromReal([3]float64{s, c, d}[i]); err != nil || v != want {
					t.Errorf("real axis %d x=%v m=%v: %v %v want %v", i, x, m, v, err, want)
				}
			}
		}
		for _, p := range jcZs {
			z := NewComplex(p[0], p[1])
			a, err := JacobiSnComplex(z.Conj(), m)
			if err != nil {
				t.Fatal(err)
			}
			b, err := JacobiSnComplex(z, m)
			if err != nil {
				t.Fatal(err)
			}
			b = b.Conj()
			if math.Float64bits(a.Re) != math.Float64bits(b.Re) || math.Float64bits(a.Im) != math.Float64bits(b.Im) {
				t.Errorf("conjugate z=%v m=%v: %v %v", z, m, a, b)
			}
			sn, cn, dn, err := JacobiSnCnDnComplex(z, m)
			if err != nil {
				t.Fatal(err)
			}
			s1, err := JacobiSnComplex(z, m)
			if err != nil {
				t.Fatal(err)
			}
			c1, err := JacobiCnComplex(z, m)
			if err != nil {
				t.Fatal(err)
			}
			d1, err := JacobiDnComplex(z, m)
			if err != nil {
				t.Fatal(err)
			}
			if sn != s1 || cn != c1 || dn != d1 {
				t.Errorf("triple z=%v m=%v", z, m)
			}
		}
	}
}

// Given bad m or z, when the functions run, then errors.As gives InvalidInputError "m" before "z".
func TestJacobiComplexRejectsInvalidInputsInOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, f := range []func(Complex[float64], float64) (Complex[float64], error){JacobiSnComplex[float64], JacobiCnComplex[float64], JacobiDnComplex[float64]} {
		for _, tc := range []struct {
			z    Complex[float64]
			m    float64
			name string
		}{
			{NewComplex(nan, 0), -0.1, "m"},
			{NewComplex(nan, 0), 1.5, "m"},
			{NewComplex(nan, 0), nan, "m"},
			{NewComplex(nan, 0), inf, "m"},
			{NewComplex(nan, 0), 0.3, "z"},
			{NewComplex(0, inf), 0.3, "z"},
		} {
			var e *InvalidInputError
			if _, err := f(tc.z, tc.m); !errors.As(err, &e) || e.Name != tc.name {
				t.Errorf("z=%v m=%v: %v, want %s", tc.z, tc.m, err, tc.name)
			}
		}
	}
	var e *InvalidInputError
	if _, _, _, err := JacobiSnCnDnComplex(NewComplex(nan, 0), 2.0); !errors.As(err, &e) || e.Name != "m" {
		t.Errorf("triple: %v", err)
	}
}
