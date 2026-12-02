package ellipticmodular

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-elliptic-modular-rust/go/internal/fixture"
)

func complexClose[T Float](t *testing.T, got, want Complex[T], tol float64) {
	t.Helper()
	if d := float64(got.Sub(want).Abs()); !(d <= tol*math.Max(float64(want.Abs()), 1)) {
		t.Fatalf("got %v want %v (distance %g)", got, want, d)
	}
}

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.0, 2.0), NewComplex(3.0, -4.0)
	for _, tc := range []struct{ got, want Complex[float64] }{
		{a.Add(b), NewComplex(4.0, -2.0)},
		{a.Sub(b), NewComplex(-2.0, 6.0)},
		{a.Mul(b), NewComplex(11.0, 2.0)},
		{a.Neg(), NewComplex(-1.0, -2.0)},
		{a.Conj(), NewComplex(1.0, -2.0)},
		{a.Scale(2), NewComplex(2.0, 4.0)},
		{ComplexZero[float64](), NewComplex(0.0, 0.0)},
	} {
		if tc.got != tc.want {
			t.Fatalf("got %v want %v", tc.got, tc.want)
		}
	}
	complexClose(t, a.Div(b), NewComplex(-0.2, 0.4), 4e-16)
	complexClose(t, NewComplex(1.0, 1.0).Div(NewComplex(1e-300, 1e300)), NewComplex(1e-300, -1e-300), 4e-16)
	complexClose(t, a.Div(NewComplex(4.0, 3.0)).Mul(NewComplex(4.0, 3.0)), a, 4e-16)
	i := NewComplex(float32(0), float32(1))
	if i.Mul(i) != ComplexOne[float32]().Neg() || ComplexFromReal(float32(2)) != NewComplex(float32(2), float32(0)) {
		t.Fatal("float32 constructors/arithmetic")
	}
	if b.NormSqr() != 25 || b.Abs() != 5 || !a.IsFinite() || NewComplex(math.NaN(), 0.0).IsFinite() {
		t.Fatal("norm or finiteness")
	}
}

func TestComplexExpLnSqrt(t *testing.T) {
	complexClose(t, NewComplex(0.0, math.Pi).Exp(), NewComplex(-1.0, 0.0), 4e-16)
	complexClose(t, NewComplex(-1.0, 0.0).Ln(), NewComplex(0.0, math.Pi), 4e-16)
	if NewComplex(0.0, 2.0).Arg() != math.Pi/2 {
		t.Fatal("argument")
	}
	for _, tc := range []struct{ z, want Complex[float64] }{
		{NewComplex(-3.0, 4.0), NewComplex(1.0, 2.0)},
		{NewComplex(3.0, -4.0), NewComplex(2.0, -1.0)},
		{NewComplex(-4.0, 0.0), NewComplex(0.0, 2.0)},
		{NewComplex(-4.0, math.Copysign(0, -1)), NewComplex(0.0, -2.0)},
	} {
		complexClose(t, tc.z.Sqrt(), tc.want, 4e-16)
	}
	if ComplexZero[float32]().Sqrt() != ComplexZero[float32]() {
		t.Fatal("zero square root")
	}
	z := NewComplex(0.3, -1.7)
	complexClose(t, z.Ln().Exp(), z, 8e-16)
	complexClose(t, z.Sqrt().Mul(z.Sqrt()), z, 8e-16)
	if !math.Signbit(NewComplex(0.0, math.Copysign(0, -1)).Sqrt().Im) {
		t.Fatal("lost negative zero")
	}
}

func TestComplexFixtureReplay(t *testing.T) {
	replayComplex[float64](t, "values.tsv")
	replayComplex[float32](t, "values_f32.tsv")
}

// At m=0 the Jacobi functions are sin(z), cos(z), and 1, expressed via exp(iz).
func replayComplex[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	number := func(row []string, col string) float64 {
		v, ok, parseErr := fixture.Float(row[table.Col(col)])
		if parseErr != nil || !ok {
			t.Fatalf("%s: %s: %v", name, col, parseErr)
		}
		return v
	}
	count, worst := 0, 0.0
	for _, row := range table.Rows {
		f := row[table.Col("function")]
		if (f != "jacobi_sn_complex" && f != "jacobi_cn_complex" && f != "jacobi_dn_complex") || row[table.Col("error")] != "-" || number(row, "b") != 0 {
			continue
		}
		z := NewComplex(T(number(row, "a")), T(number(row, "a_im")))
		iz := NewComplex(-z.Im, z.Re)
		p, n := iz.Exp(), iz.Neg().Exp()
		got := ComplexOne[T]()
		switch f {
		case "jacobi_sn_complex":
			got = p.Sub(n).Mul(NewComplex(T(0), T(-0.5)))
		case "jacobi_cn_complex":
			got = p.Add(n).Scale(0.5)
		}
		distance := math.Hypot(float64(got.Re)-number(row, "o"), float64(got.Im)-number(row, "o_im"))
		bound := number(row, "k") * float64(epsilon[T]()) * number(row, "scale")
		if !(distance <= bound) {
			t.Fatalf("%s %s z=%v: distance=%g bound=%g", name, f, z, distance, bound)
		}
		if bound > 0 {
			worst = math.Max(worst, distance/bound)
		}
		count++
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s: %d route O rows, maximum error/bound %g", name, count, worst)
}

func TestComplexFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	type real32 float32
	if !is32[real32]() || fromF64[real32](1.25) != 1.25 {
		t.Fatal("named float type")
	}
	nan, negzero := math.NaN(), math.Copysign(0, -1)
	if fmin(nan, 2) != 2 || fmax(nan, 2) != 2 || !math.IsNaN(fmin(2, nan)) || !math.IsNaN(fmax(2, nan)) || !math.Signbit(fmin(0, negzero)) || !math.Signbit(fmax(0, negzero)) {
		t.Fatal("min/max ordering")
	}
	if fmin(1.0, 2) != 1 || fmax(2.0, 1) != 2 || isFinite(nan) || isFinite(math.Inf(1)) || !isNaN(nan) {
		t.Fatal("classification")
	}
}

func TestComplexMathWrappers(t *testing.T) {
	for _, tc := range []struct{ got, want float64 }{
		{abs(-2.0), 2},
		{sqrt(4.0), 2},
		{exp(0.0), 1},
		{ln(1.0), 0},
		{sin(0.0), 0},
		{cos(0.0), 1},
		{sinh(0.0), 0},
		{cosh(0.0), 1},
		{tanh(0.0), 0},
		{asin(0.0), 0},
		{atan(0.0), 0},
		{atan2(0.0, 1), 0},
		{hypot(3.0, 4), 5},
		{floor(-1.5), -2},
		{round(-1.5), -2},
		{mul_add(2.0, 3, 4), 10},
		{scalbn(1.5, 3), 12},
	} {
		if tc.got != tc.want {
			t.Fatalf("helper got %g want %g", tc.got, tc.want)
		}
	}
}

func TestComplexInputChecks(t *testing.T) {
	nan := math.NaN()
	checks := []struct {
		err          error
		name, reason string
	}{
		{checkFinite("u", nan), "u", "must be finite"},
		{checkFiniteC("z", NewComplex(1.0, math.Inf(-1))), "z", "both parts must be finite"},
		{checkRange("m", nan, 0, 1), "m", "outside the domain of the function"},
		{checkRange("m", 1.5, 0, 1), "m", "outside the domain of the function"},
	}
	for _, tc := range checks {
		var e *InvalidInputError
		if !errors.Is(tc.err, ErrInvalidInput) || !errors.As(tc.err, &e) || e.Name != tc.name || e.Reason != tc.reason {
			t.Fatalf("check: %v", tc.err)
		}
	}
	if checkFinite("u", float32(1)) != nil || checkFiniteC("z", NewComplex(1.0, -2.0)) != nil || checkRange("m", 0.0, 0, 1) != nil || checkRange("m", float32(1), 0, 1) != nil {
		t.Fatal("valid input rejected")
	}
}

func TestComplexFloat32Edges(t *testing.T) {
	// The product is rounded before subtraction, as in Rust (an FMA would give 1).
	z := NewComplex(float32(4097), float32(16785408))
	if z.Mul(NewComplex(float32(4097), float32(1))).Re != 0 {
		t.Fatal("multiplication fused across rounding boundary")
	}
	for _, z := range []Complex[float32]{NewComplex(float32(-3), float32(4)), NewComplex(float32(3), float32(-4)), NewComplex(float32(0.3), float32(-1.7))} {
		complexClose(t, z.Ln().Exp(), z, 8*float64(epsilon[float32]()))
		complexClose(t, z.Sqrt().Mul(z.Sqrt()), z, 8*float64(epsilon[float32]()))
	}
	negativeZero := float32(math.Copysign(0, -1))
	if NewComplex(float32(-4), negativeZero).Sqrt().Im != -2 || !math.Signbit(float64(NewComplex(float32(0), negativeZero).Sqrt().Im)) {
		t.Fatal("float32 branch cut")
	}
	if ComplexZero[float64]().Ln().Re != math.Inf(-1) || ComplexFromReal(1000.0).Exp().IsFinite() {
		t.Fatal("nonfinite arithmetic must propagate")
	}
	large := NewComplex(math.MaxFloat64/2, math.MaxFloat64/2)
	if !isFinite(large.Abs()) || !math.IsInf(large.NormSqr(), 1) {
		t.Fatal("hypot must avoid squared overflow")
	}
}
