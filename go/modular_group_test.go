package ellipticmodular

import (
	"errors"
	"math"
	"testing"
)

func reduceAdapter[T Float](tau Complex[T]) (replayReduction[T], error) {
	r, err := ReduceTau(tau)
	return replayReduction[T]{Tau: r.Tau, Matrix: [4]int64{r.A, r.B, r.C, r.D}, EtaRoot: int64(r.EtaRoot)}, err
}

// Given reduce.tsv and reduce_f32.tsv, when ReduceTau is replayed, then 44 rows (5 errors) pass.
func TestReduceTauReplaysTheFixtures(t *testing.T) {
	if r := replayReduce(t, reduceAdapter[float64]); r.Rows != 44 || r.ErrorRows != 5 {
		t.Errorf("%+v", r)
	}
	if r := replayReduce(t, reduceAdapter[float32]); r.Rows != 44 || r.ErrorRows != 5 {
		t.Errorf("%+v", r)
	}
}

// Given points of the fundamental domain, when shifted or inverted, then the reduction is the same point with root -n mod 24.
func TestReduceTauInvariance(t *testing.T) {
	for _, t0 := range []Complex[float64]{NewComplex(0.1, 1.2), NewComplex(-0.4, 0.95), NewComplex(0.0, 3.0)} {
		r, err := ReduceTau(t0)
		if want := (Reduced[float64]{Tau: t0, A: 1, D: 1}); err != nil || r != want {
			t.Fatalf("%v: %+v %v", t0, r, err)
		}
		for _, n := range []int64{1, 5, -7, 24} {
			s, shiftErr := ReduceTau(NewComplex(t0.Re+float64(n), t0.Im))
			if shiftErr != nil || s.Tau.Sub(t0).Abs() > 1e-14 || int64(s.EtaRoot) != mod24(-n) {
				t.Errorf("%v + %d: %+v %v", t0, n, s, shiftErr)
			}
		}
		s, err := ReduceTau(NewComplex(-1.0, 0).Div(t0))
		if err != nil || s.Tau.Sub(t0).Abs() > 1e-14 {
			t.Errorf("-1/%v: %+v %v", t0, s, err)
		}
	}
}

// Given known points, when reduced, then the matrices and roots are the Rust values.
func TestReduceTauKnownPoints(t *testing.T) {
	r, err := ReduceTau(NewComplex(0.0, 1.0))
	if err != nil {
		t.Fatal(err)
	}
	if want := (Reduced[float64]{Tau: NewComplex(0.0, 1.0), A: 1, D: 1}); r != want {
		t.Errorf("%+v", r)
	}
	r32, err := ReduceTau(NewComplex[float32](1, 1))
	if err != nil {
		t.Fatal(err)
	}
	if r32.A != 1 || r32.B != -1 || r32.C != 0 || r32.D != 1 || r32.EtaRoot != 23 {
		t.Errorf("%+v", r32)
	}
}

// Given points requiring inversion, when reduced, then matrices, roots and factors match.
func TestReduceTauKnownInvertedPoints(t *testing.T) {
	h, err := ReduceTau(NewComplex(0.0, 0.5))
	if err != nil {
		t.Fatal(err)
	}
	if h.Tau != NewComplex(0.0, 2) || h.A != 0 || h.B != -1 || h.C != 1 || h.D != 0 || h.EtaRoot != 21 {
		t.Errorf("%+v", h)
	}
	tau := NewComplex(0.0, 0.5)
	if f := h.AutomorphyFactor(tau); f != tau {
		t.Errorf("factor %v", f)
	}
	g, err := ReduceTau(NewComplex(7.25, 0.5))
	if err != nil {
		t.Fatal(err)
	}
	if g.A*g.D-g.B*g.C != 1 || math.Abs(g.Tau.Re) > 0.5 || g.Tau.NormSqr() < 1-1e-15 {
		t.Errorf("%+v", g)
	}
}

// Given bad tau, when reduced, then errors.As gives the kind and the input name tau.
func TestReduceTauInputRules(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, bad := range []Complex[float64]{NewComplex(0.3, 0), NewComplex(0.3, -1), NewComplex(nan, 1), NewComplex(0.1, inf)} {
		var e *InvalidInputError
		if _, err := ReduceTau(bad); !errors.As(err, &e) || e.Name != "tau" {
			t.Errorf("%v: %v", bad, err)
		}
	}
	var u *UnsupportedError
	if _, err := ReduceTau(NewComplex(1e20, 1)); !errors.As(err, &u) || u.Name != "tau" {
		t.Errorf("1e20: %v", err)
	}
	if _, err := ReduceTau(NewComplex[float32](0.3, 1e-30)); err == nil {
		t.Error("float32 1e-30: no error")
	}
}
