package ellipticmodular

import (
	"errors"
	"math"
	"testing"
)

// Given the oracle tables, replay both precisions with unchanged route O/X bounds.
func TestCompleteReplay(t *testing.T) { completeReplay[float64](t, 30); completeReplay[float32](t, 25) }

func completeReplay[T Float](t *testing.T, rows int) {
	for _, tc := range []struct {
		name   string
		f      func(T) (T, error)
		errors int
	}{
		{"ellipk", Ellipk[T], 6}, {"ellipe", Ellipe[T], 5},
	} {
		r := replayReal(t, tc.name, func(a, _ T) (T, error) { return tc.f(a) })
		if r.Rows != rows || r.ErrorRows != tc.errors {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
}

func TestIncompleteReplayOracleF64AndF32(t *testing.T) {
	incompleteReplay[float64](t)
	incompleteReplay[float32](t)
}

func incompleteReplay[T Float](t *testing.T) {
	cases := map[string]func([]T) (T, error){
		"carlson_rf":        func(a []T) (T, error) { return CarlsonRf(a[0], a[1], a[2]) },
		"carlson_rd":        func(a []T) (T, error) { return CarlsonRd(a[0], a[1], a[2]) },
		"carlson_rc":        func(a []T) (T, error) { return CarlsonRc(a[0], a[1]) },
		"ellipf":            func(a []T) (T, error) { return Ellipf(a[0], a[1]) },
		"ellipe_incomplete": func(a []T) (T, error) { return EllipeIncomplete(a[0], a[1]) },
	}
	r := replayData(t, "incomplete", 3, cases)
	wantErrors := 24
	if is32[T]() {
		wantErrors = 29
	}
	if r.Rows != 336 || r.ErrorRows != wantErrors {
		t.Errorf("incomplete rows: %+v", r)
	}
}

func TestThirdKindReplayOracleAndPropertiesF64F32(t *testing.T) {
	thirdReplay[float64](t)
	thirdReplay[float32](t)
	thirdProperties[float64](t)
	thirdProperties[float32](t)
}

func thirdReplay[T Float](t *testing.T) {
	cases := map[string]func([]T) (T, error){
		"carlson_rj":         func(a []T) (T, error) { return CarlsonRj(a[0], a[1], a[2], a[3]) },
		"carlson_rg":         func(a []T) (T, error) { return CarlsonRg(a[0], a[1], a[2]) },
		"ellippi":            func(a []T) (T, error) { return Ellippi(a[0], a[1]) },
		"ellippi_incomplete": func(a []T) (T, error) { return EllippiIncomplete(a[0], a[1], a[2]) },
	}
	r := replayData(t, "third_kind", 4, cases)
	if r.Rows != 76 || r.ErrorRows != 21 {
		t.Errorf("third kind rows: %+v", r)
	}
}

func mustValue[T Float](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func closeComplete[T Float](t *testing.T, a, b T) {
	t.Helper()
	if !within(float64(abs(a-b)), float64(T(128)*epsilon[T]()*(1+abs(b)))) {
		t.Errorf("%g != %g", a, b)
	}
}

func TestEllipeLegendreRelation(t *testing.T) {
	for i := 1; i < 200; i++ {
		m := float64(i) / 200
		val := func(v float64, e error) float64 { return mustValue(t, v, e) }
		k := val(Ellipk(m))
		e := val(Ellipe(m))
		k1 := val(Ellipk(1 - m))
		e1 := val(Ellipe(1 - m))
		if math.Abs(e*k1+e1*k-k*k1-math.Pi/2) > 32*epsilon[float64]()*k*k1 {
			t.Errorf("m=%g", m)
		}
	}
}

func TestEllipeValuesAtZeroAndMonotonic(t *testing.T) {
	for _, f := range []func(float64) (float64, error){Ellipk[float64], Ellipe[float64]} {
		v, e := f(0)
		if e != nil || math.Abs(v-math.Pi/2) > 2*epsilon[float64]() {
			t.Errorf("zero: %g %v", v, e)
		}
	}
	k32, e32 := Ellipk(float32(0))
	if e32 != nil || abs(k32-float32(math.Pi/2)) > 2*epsilon[float32]() {
		t.Fatal(k32, e32)
	}
	grid := make([]float64, 0, 106)
	for i := 0; i < 100; i++ {
		grid = append(grid, -100+1.01*float64(i))
	}
	grid = append(grid, 0, 0.5, 0.9, 1-1e-4, 1-1e-8, 1-0x1p-40)
	pk, pe := 0.0, math.Inf(1)
	for _, m := range grid {
		k, ek := Ellipk(m)
		e, ee := Ellipe(m)
		if ek != nil || ee != nil || !(k > pk && e < pe) {
			t.Fatalf("m=%g: %g %g %v %v", m, k, e, ek, ee)
		}
		if m >= 0 && !(e <= math.Pi/2+1e-15 && k >= math.Pi/2-1e-15) {
			t.Errorf("m=%g", m)
		}
		pk, pe = k, e
	}
}

func TestEllipeF32AgreesWithF64(t *testing.T) {
	for _, m := range []float32{-50, -1, 0, 0.3, 0.9, 0.999, 1 - 1e-6} {
		for _, tc := range []struct {
			f32 func(float32) (float32, error)
			f64 func(float64) (float64, error)
			k   float64
		}{
			{Ellipk[float32], Ellipk[float64], 8}, {Ellipe[float32], Ellipe[float64], 64},
		} {
			a, ea := tc.f32(m)
			b, eb := tc.f64(float64(m))
			if ea != nil || eb != nil || !(math.Abs(float64(a)-b) <= tc.k*float64(epsilon[float32]())*b) {
				t.Errorf("m=%g: %g %g %v %v", m, a, b, ea, eb)
			}
		}
	}
	_, e := Ellipk(float32(2))
	if !sameError(e, errorOf("InvalidInput:m")) {
		t.Fatal(e)
	}
}

func TestEllipfDefiningProperties(t *testing.T) {
	incompleteProperties[float64](t)
	incompleteProperties[float32](t)
}

func incompleteProperties[T Float](t *testing.T) {
	// Check every error before using values in a defining identity.
	val := func(v T, e error) T { return mustValue(t, v, e) }
	for _, m := range []T{-1e6, -2, 0, 0.5, 0.99} {
		closeComplete(t, val(Ellipf(T(math.Pi/2), m)), val(Ellipk(m)))
		closeComplete(t, val(EllipeIncomplete(T(math.Pi/2), m)), val(Ellipe(m)))
		for _, phi := range []T{0.2, 1.2, 3, 20} {
			closeComplete(t, val(Ellipf(-phi, m)), -val(Ellipf(phi, m)))
			closeComplete(t, val(EllipeIncomplete(-phi, m)), -val(EllipeIncomplete(phi, m)))
		}
	}
	for _, x := range []T{0.001, 1, 1e6} {
		closeComplete(t, val(CarlsonRf(x, x, x)), 1/sqrt(x))
		for _, y := range []T{0.01, 1, 100} {
			closeComplete(t, val(CarlsonRc(x, y)), val(CarlsonRf(x, y, y)))
		}
	}
}

func thirdProperties[T Float](t *testing.T) {
	val := func(v T, e error) T { return mustValue(t, v, e) }
	for _, x := range []T{0.001, 1, 1e6} {
		closeComplete(t, val(CarlsonRg(x, x, x)), sqrt(x))
		for _, y := range []T{0, 0.1, 100} {
			closeComplete(t, val(CarlsonRj(x, y, T(1), T(1))), val(CarlsonRd(x, y, T(1))))
		}
	}
	n := 1 - epsilon[T]()*0.5
	val(Ellippi(n, 0))
	val(EllippiIncomplete(n, 0.2, 0))
	for _, n := range []T{-2, 0, 0.5, 0.99} {
		closeComplete(t, val(Ellippi(n, 0)), T(math.Pi/2)/sqrt(1-n))
		for _, m := range []T{-2, 0, 0.5, 0.99} {
			closeComplete(t, val(EllippiIncomplete(n, T(math.Pi/2), m)), val(Ellippi(n, m)))
			for _, phi := range []T{0, 0.2, 1.2, 3, 10} {
				closeComplete(t, val(EllippiIncomplete(0, phi, m)), val(Ellipf(phi, m)))
				closeComplete(t, val(EllippiIncomplete(n, -phi, m)), -val(EllippiIncomplete(n, phi, m)))
			}
		}
	}
}

func TestEllipkAGMValuesAndLimit(t *testing.T) {
	g, e := agm(1.0, sqrt(2.0))
	if e != nil || math.Abs(g-1.1981402347355922) > 2*epsilon[float64]() {
		t.Fatal(g, e)
	}
	g32, e := agm(float32(3), float32(3))
	if g32 != 3 || e != nil {
		t.Fatal(g32, e)
	}
	_, e = agm(1.0, 0.0)
	if !errors.Is(e, ErrNoConvergence) {
		t.Fatal(e)
	}
}

func TestEllipkInputRules(t *testing.T) {
	_, a := Ellipk(1.5)
	_, b := Ellipe(float32(math.NaN()))
	_, c := Ellipk(math.Inf(-1))
	for _, e := range []error{a, b, c} {
		if !sameError(e, errorOf("InvalidInput:m")) {
			t.Fatal(e)
		}
	}
	_, e := Ellipk(float32(1))
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	v, e := Ellipe(float32(1))
	if v != 1 || e != nil {
		t.Fatal(v, e)
	}
}
