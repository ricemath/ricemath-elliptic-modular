package ellipticmodular

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"strings"
	"testing"
)

func thetaFunctions[T Float](prime bool) []func(Complex[T], Complex[T]) (Complex[T], error) {
	if prime {
		return []func(Complex[T], Complex[T]) (Complex[T], error){Theta1Prime[T], Theta2Prime[T], Theta3Prime[T], Theta4Prime[T]}
	}
	return []func(Complex[T], Complex[T]) (Complex[T], error){Theta1[T], Theta2[T], Theta3[T], Theta4[T]}
}

// Given all theta fixtures, when evaluated in both types, then all bounds and error names hold.
func TestTheta1Theta2Theta3Theta4Replays(t *testing.T) {
	thetaReplay[float64](t, 9)
	thetaReplay[float32](t, 16)
}

func thetaReplay[T Float](t *testing.T, errors int) {
	t.Helper()
	for i, f := range thetaFunctions[T](false) {
		r := replayComplexValues(t, []string{"theta1", "theta2", "theta3", "theta4"}[i], f)
		if r.Rows != 119 || r.ErrorRows != errors {
			t.Errorf("%+v", r)
		}
	}
}

// Given derivative and tau tables, when all four components run, then oracle bounds and errors hold.
func TestTheta1PrimeAndThetaTauReplays(t *testing.T) {
	thetaData[float64](t, false)
	thetaData[float32](t, false)
	thetaData[float64](t, true)
	thetaData[float32](t, true)
}

func thetaData[T Float](t *testing.T, tau bool) {
	t.Helper()
	base := "theta_prime"
	wantRows, wantErrors := 29, 5
	if tau {
		base = "theta_tau"
		wantRows, wantErrors = 57, 7
	}
	path := fixturePath[T]("data", base)
	name := base + ".tsv"
	if is32[T]() {
		name = base + "_f32.tsv"
	}
	data, e := fs.ReadFile(os.DirFS("../tests/data"), name)
	if e != nil {
		t.Fatal(e)
	}
	rows, errorRows := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		rows++
		z := NewComplex(T(num(c[1])), T(num(c[2])))
		q := NewComplex(T(num(c[3])), T(num(c[4])))
		var values [4]Complex[T]
		var errs [4]error
		if tau {
			v, err := ThetaTau(z, q)
			values = v
			for i := range errs {
				errs[i] = err
			}
		} else {
			for i, f := range thetaFunctions[T](true) {
				values[i], errs[i] = f(z, q)
			}
		}
		if c[5] != "ok" {
			errorRows++
		}
		for i, v := range values {
			if c[5] != "ok" {
				if !sameError(errs[i], errorOf(c[5])) {
					t.Errorf("%s component %d: %v", line, i, errs[i])
				}
				continue
			}
			offset := 6 + 4*i
			delta := math.Hypot(float64(v.Re)-num(c[offset]), float64(v.Im)-num(c[offset+1]))
			bound := num(c[offset+2]) * num(c[offset+3]) * eps[T]()
			if errs[i] != nil || !within(delta, bound) {
				t.Errorf("%s component %d: %v %v delta=%g bound=%g", line, i, v, errs[i], delta, bound)
			}
		}
	}
	t.Logf("%s: rows=%d errors=%d", path, rows, errorRows)
	if rows != wantRows || errorRows != wantErrors {
		t.Errorf("counts: %d %d", rows, errorRows)
	}
}

func thetaClose[T Float](t *testing.T, a, b Complex[T], k T) {
	t.Helper()
	if !within(float64(a.Sub(b).Abs()), float64(T(k*epsilon[T]())*(1+b.Abs()))) {
		t.Errorf("%v != %v", a, b)
	}
}

func thetaMust[T Float](t *testing.T, v Complex[T], e error) Complex[T] {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func thetaEval[T Float](t *testing.T, n int, z, q Complex[T], prime bool) Complex[T] {
	t.Helper()
	v, e := thetaFunctions[T](prime)[n](z, q)
	return thetaMust(t, v, e)
}
func thetaFourth[T Float](v Complex[T]) Complex[T] { v2 := v.Mul(v); return v2.Mul(v2) }

// Given theta-null inputs, when evaluated, then Jacobi's fourth-power identity and theta1(0)=0 hold.
func TestThetaJacobiIdentityAndZero(t *testing.T) {
	for _, q := range []Complex[float64]{NewComplex(0.1, 0.0), NewComplex(0.5, 0.0), NewComplex(0.3, 0.4), NewComplex(-0.2, 0.55)} {
		z := ComplexZero[float64]()
		a := thetaEval(t, 1, z, q, false)
		b := thetaEval(t, 2, z, q, false)
		c := thetaEval(t, 3, z, q, false)
		delta := thetaFourth(a).Add(thetaFourth(c)).Sub(thetaFourth(b)).Abs()
		if delta > 64*0x1p-52*math.Pow(b.Abs(), 4) || thetaEval(t, 0, z, q, false) != z {
			t.Errorf("q=%v delta=%g", q, delta)
		}
	}
}

// Given complex arguments, when shifted by periods, then periodic and quasi-periodic laws hold.
func TestThetaPeriodsAndQuasiPeriod(t *testing.T) {
	z, q := NewComplex(0.4, 0.3), NewComplex(0.3, 0.4)
	shift := z.Add(ComplexFromReal(math.Pi))
	a, b := thetaEval(t, 2, z, q, false), thetaEval(t, 0, z, q, false)
	thetaClose(t, thetaEval(t, 2, shift, q, false), a, 64)
	thetaClose(t, thetaEval(t, 0, shift, q, false), b.Neg(), 64)
	piTau := NewComplex(0.0, -1).Mul(q.Ln())
	want := NewComplex(0.0, -2).Mul(z).Exp().Mul(a).Div(q)
	thetaClose(t, thetaEval(t, 2, z.Add(piTau), q, false), want, 64)
}

// Given real inputs, when theta runs, then imaginary parts vanish to rounding accuracy.
func TestThetaRealInputs(t *testing.T) {
	for _, q := range []float64{0.1, 0.5} {
		for _, z := range []float64{0.2, 1.3} {
			for _, f := range thetaFunctions[float64](false) {
				v, e := f(ComplexFromReal(z), ComplexFromReal(q))
				if e != nil || math.Abs(v.Im) > 4*0x1p-52 {
					t.Errorf("%v %v", v, e)
				}
			}
		}
	}
}

// Given competing invalid inputs, when checked, then the Rust error precedence is retained.
func TestThetaInputErrorsAndOrder(t *testing.T) {
	nan := NewComplex(math.NaN(), 0.0)
	z := NewComplex(0.4, 0.3)
	for _, prime := range []bool{false, true} {
		for _, f := range thetaFunctions[float64](prime) {
			for _, tc := range []struct {
				z, q Complex[float64]
				want string
			}{
				{z, ComplexFromReal(0.7), "Unsupported:q"},
				{z, ComplexOne[float64](), "InvalidInput:q"},
				{nan, ComplexFromReal(0.5), "InvalidInput:z"},
				{nan, ComplexOne[float64](), "InvalidInput:q"},
				{nan, ComplexFromReal(0.7), "InvalidInput:z"},
				{nan, ComplexZero[float64](), "InvalidInput:z"},
			} {
				_, e := f(tc.z, tc.q)
				if !sameError(e, errorOf(tc.want)) {
					t.Errorf("%v want %s", e, tc.want)
				}
			}
		}
	}
}

// Given derivative inputs, when evaluated, then parity, periodicity and Jacobi's derivative identity hold.
func TestTheta1PrimeOracleAndProperties(t *testing.T) {
	thetaPrimeProperties[float64](t)
	thetaPrimeProperties[float32](t)
}

func thetaPrimeProperties[T Float](t *testing.T) {
	t.Helper()
	zero := ComplexZero[T]()
	for _, p := range [][2]float64{{0.1, 0}, {-0.3, 0}, {0, 0.4}, {0.3, 0.3}, {0.6, 0}, {0, 0.6}} {
		q := NewComplex(T(p[0]), T(p[1]))
		want := thetaEval(t, 1, zero, q, false).Mul(thetaEval(t, 2, zero, q, false)).Mul(thetaEval(t, 3, zero, q, false))
		thetaClose(t, thetaEval(t, 0, zero, q, true), want, 256)
		for _, p := range [][2]float64{{0.5, 0.5}, {3, -2}} {
			z := NewComplex(T(p[0]), T(p[1]))
			for i := range 4 {
				want := thetaEval(t, i, z, q, true)
				if i != 0 {
					want = want.Neg()
				}
				thetaClose(t, thetaEval(t, i, z.Neg(), q, true), want, 256)
			}
			thetaClose(t, thetaEval(t, 2, z.Add(ComplexFromReal(T(math.Pi))), q, true), thetaEval(t, 2, z, q, true), 256)
		}
	}
	for _, f := range thetaFunctions[T](true) {
		v, e := f(NewComplex[T](1, 1), zero)
		if e != nil || v != zero {
			t.Errorf("%v %v", v, e)
		}
	}
}

// Given logarithmic nomes near the term cap, when summed, then convergence respects derivative weights.
func TestThetaLogarithmicSeriesObeysTermLimit(t *testing.T) {
	for _, tc := range []struct {
		lam       float64
		prime, ok bool
	}{{0.0013, false, true}, {0.00114327, true, false}, {0.0009, false, false}, {0.00099, false, false}} {
		_, e := theta(3, ComplexZero[float64](), NewComplex(-tc.lam, 0.0), tc.prime, new(Complex[float64]))
		var convergence *NoConvergenceError
		if tc.ok && e != nil || !tc.ok && !errors.As(e, &convergence) {
			t.Errorf("%+v: %v", tc, e)
		}
	}
}

// Given upper-half-plane tau, when transformed, then bounds, identities and nome agreement hold.
func TestThetaTauBoundsAndIdentities(t *testing.T) {
	thetaTauProperties[float64](t)
	thetaTauProperties[float32](t)
}

func thetaTauProperties[T Float](t *testing.T) {
	t.Helper()
	c := func(r, i float64) Complex[T] { return NewComplex(T(r), T(i)) }
	for _, tau := range []Complex[T]{c(0, 1), c(0.3, 0.02), c(-2.7, 0.08), c(0.5, 0.17)} {
		zero, e := ThetaTau(ComplexZero[T](), tau)
		if e != nil {
			t.Fatal(e)
		}
		thetaClose(t, thetaFourth(zero[2]), thetaFourth(zero[1]).Add(thetaFourth(zero[3])), 4096)
		z := c(0.2, -0.1)
		v, e := ThetaTau(z, tau)
		if e != nil {
			t.Fatal(e)
		}
		shifted, e := ThetaTau(z.Add(c(math.Pi, 0)), tau)
		if e != nil {
			t.Fatal(e)
		}
		quasi, e := ThetaTau(z.Add(tau.Scale(T(math.Pi))), tau)
		if e != nil {
			t.Fatal(e)
		}
		factor := c(0, -1).Mul(tau.Scale(T(math.Pi)).Add(z.Scale(2))).Exp()
		for i := range 4 {
			sign := T(1)
			if i < 2 {
				sign = -1
			}
			thetaClose(t, shifted[i], v[i].Scale(sign), 4096)
			sign = 1
			if i == 0 || i == 3 {
				sign = -1
			}
			thetaClose(t, quasi[i], factor.Mul(v[i].Scale(sign)), 4096)
		}
	}
	for _, tau := range []Complex[T]{c(0, 0.17), c(0.4, 0.5), c(-0.8, 3)} {
		z := c(0.3, 0.2)
		q := c(0, math.Pi).Mul(tau).Exp()
		v, e := ThetaTau(z, tau)
		if e != nil {
			t.Fatal(e)
		}
		for i := range 4 {
			thetaClose(t, v[i], thetaEval(t, i, z, q, false), 4096)
		}
	}
}
