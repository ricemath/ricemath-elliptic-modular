package ellipticmodular

import (
	"errors"
	"math"
	"testing"
)

var etaTaus = [][2]float64{{0.1, 0.8}, {0.3, 0.2}, {0, 2}, {-0.45, 0.05}}

// Given the dedekind_eta rows, when replayed in both types, then 23 rows (5 errors) pass.
func TestDedekindEtaReplays(t *testing.T) {
	f64 := func(a, _ Complex[float64]) (Complex[float64], error) { return DedekindEta(a) }
	f32 := func(a, _ Complex[float32]) (Complex[float32], error) { return DedekindEta(a) }
	if r := replayComplexValues(t, "dedekind_eta", f64); r.Rows != 23 || r.ErrorRows != 5 {
		t.Errorf("%+v", r)
	}
	if r := replayComplexValues(t, "dedekind_eta", f32); r.Rows != 23 || r.ErrorRows != 5 {
		t.Errorf("%+v", r)
	}
}

// Given tau, when tau+1 and -1/tau are evaluated, then eta follows its transformation laws.
func TestDedekindEtaTranslationAndInversion(t *testing.T) {
	phase := NewComplex(0, math.Pi/12).Exp()
	for _, p := range etaTaus {
		tau := NewComplex(p[0], p[1])
		eta, err := DedekindEta(tau)
		if err != nil {
			t.Fatal(err)
		}
		shift, err := DedekindEta(tau.Add(ComplexOne[float64]()))
		if err != nil {
			t.Fatal(err)
		}
		want := phase.Mul(eta)
		if d := shift.Sub(want).Abs(); d > 64*0x1p-52*(1+want.Abs()) {
			t.Errorf("translation %v: %v want %v", tau, shift, want)
		}
		inv, err := DedekindEta(NewComplex(-1.0, 0).Div(tau))
		if err != nil {
			t.Fatal(err)
		}
		want = NewComplex(p[1], -p[0]).Sqrt().Mul(eta)
		if d := inv.Sub(want).Abs(); d > 256*0x1p-52*(1+want.Abs()) {
			t.Errorf("inversion %v: %v want %v", tau, inv, want)
		}
	}
}

// Given tau = i, when eta runs, then eta(i) = Gamma(1/4)/(2 pi^(3/4)).
func TestDedekindEtaValueAtI(t *testing.T) {
	want := 3.625609908221908 / (2 * math.Pow(math.Pi, 0.75))
	got, err := DedekindEta(NewComplex(0.0, 1.0))
	if err != nil || math.Abs(got.Re-want) > 16*0x1p-52 || math.Abs(got.Im) > 4*0x1p-52 {
		t.Errorf("%v %v", got, err)
	}
}

// Given tau not in the upper half plane, when eta and E2 run, then InvalidInputError "tau".
func TestDedekindEtaInvalidTau(t *testing.T) {
	for _, tau := range []Complex[float64]{NewComplex(0.0, 0), NewComplex(math.NaN(), 1)} {
		var e, e2 *InvalidInputError
		_, err := DedekindEta(tau)
		_, err2 := EisensteinE2(tau)
		if !errors.As(err, &e) || e.Name != "tau" || !errors.As(err2, &e2) || e2.Name != "tau" {
			t.Errorf("%v: %v %v", tau, err, err2)
		}
	}
}

// Given tau near the imaginary axis in float32, when eta runs, then its small Im part is kept (reference: float64 eta).
func TestEtaImaginaryComponentRetainsSmallProductTerms(t *testing.T) {
	want, err := DedekindEta(NewComplex(1.0/256, 1.0))
	if err != nil {
		t.Fatal(err)
	}
	got, err := DedekindEta(NewComplex[float32](1.0/256, 1.0))
	if e := math.Abs(float64(got.Im) - want.Im); err != nil || e > 2*0x1p-23*math.Abs(want.Im) {
		t.Errorf("%v: error %g", got, e)
	}
}

// Given tau = i in float32, when E2 runs, then E2(i) = 3/pi with an exactly zero imaginary part.
func TestE2AtIRetainsSmallSeriesTerms(t *testing.T) {
	got, err := EisensteinE2(NewComplex[float32](0, 1))
	want := 3 / math.Pi
	if e := math.Abs(float64(got.Re) - want); err != nil || e > 2*0x1p-23*want || math.Float32bits(got.Im) != 0 {
		t.Errorf("%v: error %g", got, e)
	}
}
