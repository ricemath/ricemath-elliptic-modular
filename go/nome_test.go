package ellipticmodular

import (
	"errors"
	"math"
	"testing"
)

// Given nome fixtures, when both types are replayed, then values and named errors match Rust.
func TestNomeAndParameterFromNomeReplays(t *testing.T) {
	nomeReplay[float64](t, 22, 23)
	nomeReplay[float32](t, 17, 22)
}

func nomeReplay[T Float](t *testing.T, nn, np int) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(T) (T, error)
		rows, errors int
	}{
		{"nome", Nome[T], nn, 4}, {"parameter_from_nome", ParameterFromNome[T], np, 3},
	} {
		r := replayReal(t, tc.name, func(a, _ T) (T, error) { return tc.f(a) })
		if r.Rows != tc.rows || r.ErrorRows != tc.errors {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
}

// Given increasing parameters, when converted and inverted, then nomes increase and parameters return.
func TestNomeInversePairAndMonotonicity(t *testing.T) {
	previous := 0.0
	for _, m := range []float64{1e-10, 0.01, 0.3, 0.5, 0.51, 0.9, 0.999} {
		q, e := Nome(m)
		recovered, e2 := ParameterFromNome(q)
		if e != nil || e2 != nil || math.Abs(recovered-m) > 64*0x1p-52*m || q <= previous {
			t.Errorf("m=%g: %g %g %v %v", m, q, recovered, e, e2)
		}
		previous = q
	}
}

// Given a tiny parameter, when Nome runs, then q approaches m/16 with relative accuracy.
func TestNomeTinyParameterLimit(t *testing.T) {
	m := 1e-300
	want := m / 16
	got, e := Nome(m)
	if e != nil || math.Abs(got-want) > 4*0x1p-52*want {
		t.Fatalf("%g %v", got, e)
	}
}

// Given endpoints and invalid inputs, when converted, then endpoints are exact and errors name the input.
func TestNomeEndpointsAndInputRules(t *testing.T) {
	for _, tc := range []struct {
		f       func(float64) (float64, error)
		x, want float64
	}{
		{Nome[float64], 0, 0}, {Nome[float64], 1, 1}, {ParameterFromNome[float64], 0, 0}, {ParameterFromNome[float64], 0.95, 1},
	} {
		if v, e := tc.f(tc.x); e != nil || v != tc.want {
			t.Errorf("%g %v", v, e)
		}
	}
	for _, tc := range []struct {
		f    func(float64) (float64, error)
		name string
	}{{Nome[float64], "m"}, {ParameterFromNome[float64], "q"}} {
		for _, x := range []float64{-0.1, 1.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e := tc.f(x)
			var invalid *InvalidInputError
			if !errors.As(e, &invalid) || invalid.Name != tc.name {
				t.Errorf("%g: %v", x, e)
			}
		}
	}
}
