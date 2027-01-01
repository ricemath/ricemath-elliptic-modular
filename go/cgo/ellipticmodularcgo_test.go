//go:build cgo && ricemath_capi

package ellipticmodularcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	em "ricemath.com/elliptic-modular"
	"ricemath.com/elliptic-modular/internal/fixture"
)

type pair struct{ native, pure any }

func ports(f32 bool) map[string]pair {
	entries := []struct {
		name     string
		f64, f32 pair
	}{
		{"ellipk", pair{Ellipk, em.Ellipk[float64]}, pair{EllipkF32, em.Ellipk[float32]}},
		{"ellipe", pair{Ellipe, em.Ellipe[float64]}, pair{EllipeF32, em.Ellipe[float32]}},
		{"nome", pair{Nome, em.Nome[float64]}, pair{NomeF32, em.Nome[float32]}},
		{"parameter_from_nome", pair{ParameterFromNome, em.ParameterFromNome[float64]}, pair{ParameterFromNomeF32, em.ParameterFromNome[float32]}},
		{"jacobi_sn", pair{JacobiSn, em.JacobiSn[float64]}, pair{JacobiSnF32, em.JacobiSn[float32]}},
		{"jacobi_cn", pair{JacobiCn, em.JacobiCn[float64]}, pair{JacobiCnF32, em.JacobiCn[float32]}},
		{"jacobi_dn", pair{JacobiDn, em.JacobiDn[float64]}, pair{JacobiDnF32, em.JacobiDn[float32]}},
		{"jacobi_am", pair{JacobiAm, em.JacobiAm[float64]}, pair{JacobiAmF32, em.JacobiAm[float32]}},
		{"jacobi_sn_cn_dn", pair{JacobiSnCnDn, em.JacobiSnCnDn[float64]}, pair{JacobiSnCnDnF32, em.JacobiSnCnDn[float32]}},
		{"jacobi_sn_complex", pair{JacobiSnComplex, em.JacobiSnComplex[float64]}, pair{JacobiSnComplexF32, em.JacobiSnComplex[float32]}},
		{"jacobi_cn_complex", pair{JacobiCnComplex, em.JacobiCnComplex[float64]}, pair{JacobiCnComplexF32, em.JacobiCnComplex[float32]}},
		{"jacobi_dn_complex", pair{JacobiDnComplex, em.JacobiDnComplex[float64]}, pair{JacobiDnComplexF32, em.JacobiDnComplex[float32]}},
		{"jacobi_sn_cn_dn_complex", pair{JacobiSnCnDnComplex, em.JacobiSnCnDnComplex[float64]}, pair{JacobiSnCnDnComplexF32, em.JacobiSnCnDnComplex[float32]}},
		{"theta1", pair{Theta1, em.Theta1[float64]}, pair{Theta1F32, em.Theta1[float32]}},
		{"theta2", pair{Theta2, em.Theta2[float64]}, pair{Theta2F32, em.Theta2[float32]}},
		{"theta3", pair{Theta3, em.Theta3[float64]}, pair{Theta3F32, em.Theta3[float32]}},
		{"theta4", pair{Theta4, em.Theta4[float64]}, pair{Theta4F32, em.Theta4[float32]}},
		{"dedekind_eta", pair{DedekindEta, em.DedekindEta[float64]}, pair{DedekindEtaF32, em.DedekindEta[float32]}},
		{"eisenstein_e4", pair{EisensteinE4, em.EisensteinE4[float64]}, pair{EisensteinE4F32, em.EisensteinE4[float32]}},
		{"eisenstein_e6", pair{EisensteinE6, em.EisensteinE6[float64]}, pair{EisensteinE6F32, em.EisensteinE6[float32]}},
		{"modular_discriminant", pair{ModularDiscriminant, em.ModularDiscriminant[float64]}, pair{ModularDiscriminantF32, em.ModularDiscriminant[float32]}},
		{"klein_j", pair{KleinJ, em.KleinJ[float64]}, pair{KleinJF32, em.KleinJ[float32]}},
		{"weierstrass_g2", pair{WeierstrassG2, em.WeierstrassG2[float64]}, pair{WeierstrassG2F32, em.WeierstrassG2[float32]}},
		{"weierstrass_g3", pair{WeierstrassG3, em.WeierstrassG3[float64]}, pair{WeierstrassG3F32, em.WeierstrassG3[float32]}},
		{"weierstrass_p", pair{WeierstrassP, em.WeierstrassP[float64]}, pair{WeierstrassPF32, em.WeierstrassP[float32]}},
		{"weierstrass_p_prime", pair{WeierstrassPPrime, em.WeierstrassPPrime[float64]}, pair{WeierstrassPPrimeF32, em.WeierstrassPPrime[float32]}},
		{"reduce_tau", pair{ReduceTau, em.ReduceTau[float64]}, pair{ReduceTauF32, em.ReduceTau[float32]}},
		{"carlson_rf", pair{CarlsonRf, em.CarlsonRf[float64]}, pair{CarlsonRfF32, em.CarlsonRf[float32]}},
		{"carlson_rd", pair{CarlsonRd, em.CarlsonRd[float64]}, pair{CarlsonRdF32, em.CarlsonRd[float32]}},
		{"carlson_rc", pair{CarlsonRc, em.CarlsonRc[float64]}, pair{CarlsonRcF32, em.CarlsonRc[float32]}},
		{"ellipf", pair{Ellipf, em.Ellipf[float64]}, pair{EllipfF32, em.Ellipf[float32]}},
		{"ellipe_incomplete", pair{EllipeIncomplete, em.EllipeIncomplete[float64]}, pair{EllipeIncompleteF32, em.EllipeIncomplete[float32]}},
		{"carlson_rj", pair{CarlsonRj, em.CarlsonRj[float64]}, pair{CarlsonRjF32, em.CarlsonRj[float32]}},
		{"carlson_rg", pair{CarlsonRg, em.CarlsonRg[float64]}, pair{CarlsonRgF32, em.CarlsonRg[float32]}},
		{"ellippi", pair{Ellippi, em.Ellippi[float64]}, pair{EllippiF32, em.Ellippi[float32]}},
		{"ellippi_incomplete", pair{EllippiIncomplete, em.EllippiIncomplete[float64]}, pair{EllippiIncompleteF32, em.EllippiIncomplete[float32]}},
		{"jacobi_sn_cn_dn_any_m", pair{JacobiSnCnDnAnyM, em.JacobiSnCnDnAnyM[float64]}, pair{JacobiSnCnDnAnyMF32, em.JacobiSnCnDnAnyM[float32]}},
		{"jacobi_sn_any_m", pair{JacobiSnAnyM, em.JacobiSnAnyM[float64]}, pair{JacobiSnAnyMF32, em.JacobiSnAnyM[float32]}},
		{"jacobi_cn_any_m", pair{JacobiCnAnyM, em.JacobiCnAnyM[float64]}, pair{JacobiCnAnyMF32, em.JacobiCnAnyM[float32]}},
		{"jacobi_dn_any_m", pair{JacobiDnAnyM, em.JacobiDnAnyM[float64]}, pair{JacobiDnAnyMF32, em.JacobiDnAnyM[float32]}},
		{"jacobi_arcsn", pair{JacobiArcsn, em.JacobiArcsn[float64]}, pair{JacobiArcsnF32, em.JacobiArcsn[float32]}},
		{"jacobi_arccn", pair{JacobiArccn, em.JacobiArccn[float64]}, pair{JacobiArccnF32, em.JacobiArccn[float32]}},
		{"jacobi_arcdn", pair{JacobiArcdn, em.JacobiArcdn[float64]}, pair{JacobiArcdnF32, em.JacobiArcdn[float32]}},
		{"jacobi_epsilon", pair{JacobiEpsilon, em.JacobiEpsilon[float64]}, pair{JacobiEpsilonF32, em.JacobiEpsilon[float32]}},
		{"jacobi_zeta", pair{JacobiZeta, em.JacobiZeta[float64]}, pair{JacobiZetaF32, em.JacobiZeta[float32]}},
	}
	result := make(map[string]pair, len(entries))
	for _, entry := range entries {
		p := entry.f64
		if f32 {
			p = entry.f32
		}
		result[entry.name] = p
	}
	return result
}

func number(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

func table(t testing.TB, name string) *fixture.Table {
	v, err := fixture.Read("../testdata/fixtures/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func invoke(fn any, a, b em.Complex[float64], bad ...int) ([]float64, error) {
	f := reflect.ValueOf(fn)
	args := make([]reflect.Value, f.Type().NumIn())
	for i := range args {
		z := a
		if i > 0 {
			z = b
		}
		if len(bad) > 0 && i == bad[0] {
			z.Re = math.NaN()
		}
		v := reflect.New(f.Type().In(i)).Elem()
		if v.Kind() == reflect.Struct {
			v.FieldByName("Re").SetFloat(z.Re)
			v.FieldByName("Im").SetFloat(z.Im)
		} else {
			v.SetFloat(z.Re)
		}
		args[i] = v
	}
	out := f.Call(args)
	if e := out[len(out)-1].Interface(); e != nil {
		callErr, ok := e.(error)
		if !ok {
			panic("invoked function returned a non-error value")
		}
		return nil, callErr
	}
	values := make([]float64, 0, 2*(len(out)-1))
	for _, v := range out[:len(out)-1] {
		if v.Kind() == reflect.Struct {
			if v.FieldByName("Tau").IsValid() {
				v = v.FieldByName("Tau")
			}
			values = append(values, v.FieldByName("Re").Float(), v.FieldByName("Im").Float())
		} else {
			values = append(values, v.Float(), 0)
		}
	}
	return values, nil
}

func errorKey(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *em.InvalidInputError
	var unsupported *em.UnsupportedError
	var noValue *em.NoValueError
	var noConvergence *em.NoConvergenceError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &unsupported):
		return "Unsupported:" + unsupported.Name
	case errors.As(err, &noValue):
		return "NoValue"
	case errors.As(err, &noConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

// Given every fixture row, both implementations must meet the oracle and agreement bounds.
func TestAgreement(t *testing.T) {
	for _, tc := range []struct {
		suffix string
		ports  map[string]pair
		eps    float64
	}{{"", ports(false), 0x1p-52}, {"_f32", ports(true), 0x1p-23}} {
		data := table(t, "values"+tc.suffix)
		equal, total := 0, 0
		for _, row := range data.Rows {
			col := func(n string) string { return row[data.Col(n)] }
			p, ok := tc.ports[col("function")]
			if !ok {
				continue
			}
			a := em.NewComplex(number(col("a")), number(col("a_im")))
			b := em.NewComplex(number(col("b")), number(col("b_im")))
			native, ne := invoke(p.native, a, b)
			pure, pe := invoke(p.pure, a, b)
			if errorKey(ne) != col("error") || errorKey(pe) != col("error") {
				t.Errorf("%s%s a=%v b=%v: %v / %v", col("function"), tc.suffix, a, b, ne, pe)
				continue
			}
			if ne != nil {
				continue
			}
			bound := number(col("k")) * tc.eps * number(col("scale"))
			o, oi := number(col("o")), number(col("o_im"))
			if !(math.Hypot(native[0]-o, native[1]-oi) <= bound && math.Hypot(pure[0]-o, pure[1]-oi) <= bound && math.Hypot(native[0]-pure[0], native[1]-pure[1]) <= 2*bound) {
				t.Errorf("%s%s a=%v b=%v: native %v pure %v oracle (%g,%g) bound %g", col("function"), tc.suffix, a, b, native, pure, o, oi, bound)
			}
			total++
			if math.Float64bits(native[0]) == math.Float64bits(pure[0]) && math.Float64bits(native[1]) == math.Float64bits(pure[1]) {
				equal++
			}
		}
		if total == 0 {
			t.Fatal("no successful rows")
		}
		t.Logf("%s: %d/%d successful rows have equal bits", "values"+tc.suffix, equal, total)
	}
}

// Given each wrapper, valid calls and invalid arguments retain values and typed input names.
func TestAllWrappers(t *testing.T) {
	for _, registry := range []map[string]pair{ports(false), ports(true)} {
		for name, p := range registry {
			a, b := em.NewComplex(0.2, 0.1), em.NewComplex(0.3, 0.8)
			if name == "jacobi_arcdn" {
				a.Re = 0.9
			}
			if strings.HasPrefix(name, "theta") {
				b = em.NewComplex(0.1, 0.05)
			}
			if reflect.TypeOf(p.native).NumIn() == 1 {
				a = em.NewComplex(0.2, 1.1)
			}
			n, ne := invoke(p.native, a, b)
			g, ge := invoke(p.pure, a, b)
			if ne != nil || ge != nil {
				t.Errorf("%s valid: %v / %v", name, ne, ge)
				continue
			}
			for i := range n {
				if !(math.Abs(n[i]-g[i]) <= 1e-5*(1+math.Abs(g[i]))) {
					t.Errorf("%s: %v / %v", name, n, g)
				}
			}
			for i := 0; i < reflect.TypeOf(p.native).NumIn(); i++ {
				_, ne = invoke(p.native, a, b, i)
				_, ge = invoke(p.pure, a, b, i)
				if ne == nil || errorKey(ne) != errorKey(ge) || ne.Error() != ge.Error() {
					t.Errorf("%s argument %d: %v / %v", name, i, ne, ge)
				}
			}
		}
	}
}

// Given eight simultaneous callers, each call owns its value and its error details.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 100 {
				m := float64(id) / 16
				if (id+j)%2 == 0 {
					m = 2 + float64(id)
				}
				n, ne := Ellipk(m)
				g, ge := em.Ellipk(m)
				if errorKey(ne) != errorKey(ge) || (ne == nil && math.Abs(n-g) > 1e-14) {
					t.Errorf("caller %d m=%g: %g %v / %g %v", id, m, n, ne, g, ge)
				}
				z := em.NewComplex(float64(id)/10, 1.0)
				if (id+j)%3 == 0 {
					z.Im = -1
				}
				_, ne = EisensteinE4(z)
				_, ge = em.EisensteinE4(z)
				if errorKey(ne) != errorKey(ge) {
					t.Errorf("caller %d: %v / %v", id, ne, ge)
				}
			}
		}()
	}
	wg.Wait()
}

func firstInput(b *testing.B, name string) em.Complex[float64] {
	data := table(b, "values")
	for _, row := range data.Rows {
		if row[data.Col("function")] == name && row[data.Col("error")] == "-" {
			return em.NewComplex(number(row[data.Col("a")]), number(row[data.Col("a_im")]))
		}
	}
	panic("missing good row")
}

func bench[A, R any](b *testing.B, input A, f func(A) (R, error)) {
	b.ResetTimer()
	for range b.N {
		if _, err := f(input); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEisensteinE4Go(b *testing.B) {
	bench(b, firstInput(b, "eisenstein_e4"), em.EisensteinE4[float64])
}

func BenchmarkEisensteinE4Cgo(b *testing.B) {
	bench(b, firstInput(b, "eisenstein_e4"), EisensteinE4)
}

func BenchmarkEllipkGo(b *testing.B)  { bench(b, firstInput(b, "ellipk").Re, em.Ellipk[float64]) }
func BenchmarkEllipkCgo(b *testing.B) { bench(b, firstInput(b, "ellipk").Re, Ellipk) }

// Given reduction fixtures, both precisions preserve the matrix, root and automorphy factor.
func TestReduction(t *testing.T) {
	checkReduction[float64](t, "", ReduceTau, AutomorphyFactor, 0x1p-52)
	checkReduction[float32](t, "_f32", ReduceTauF32, AutomorphyFactorF32, 0x1p-23)
}

func checkReduction[T em.Float](t *testing.T, suffix string, reduce func(em.Complex[T]) (em.Reduced[T], error), factor func(em.Reduced[T], em.Complex[T]) (em.Complex[T], error), eps float64) {
	data := table(t, "reduce"+suffix)
	for _, row := range data.Rows {
		col := func(n string) string { return row[data.Col(n)] }
		tau := em.NewComplex(T(number(col("tau"))), T(number(col("tau_im"))))
		r, err := reduce(tau)
		g, ge := em.ReduceTau(tau)
		if errorKey(err) != col("error") || errorKey(ge) != col("error") {
			t.Errorf("%s tau %v: %v / %v", suffix, tau, err, ge)
			continue
		}
		if err != nil {
			continue
		}
		if r != g {
			t.Errorf("%s tau %v: %+v / %+v", suffix, tau, r, g)
		}
		if col("exact") == "1" {
			matrix := [5]int64{r.A, r.B, r.C, r.D, int64(r.EtaRoot)}
			for i, n := range []string{"a", "b", "c", "d", "r"} {
				if matrix[i] != int64(number(col(n))) {
					t.Errorf("%s %s: %d != %s", suffix, n, matrix[i], col(n))
				}
			}
			if !(math.Hypot(float64(r.Tau.Re)-number(col("t")), float64(r.Tau.Im)-number(col("t_im"))) <= number(col("k"))*eps*number(col("scale"))) {
				t.Errorf("%s oracle tau %v: %+v", suffix, tau, r)
			}
		}
		v, e := factor(r, tau)
		want := g.AutomorphyFactor(tau)
		if e != nil || v != want {
			t.Errorf("%s factor tau %v: %v %v / %v", suffix, tau, v, e, want)
		}
	}
}

// TestSharedFreshEllipk completes the shared input chain through pure Go, cgo and C.
func TestSharedFreshEllipk(t *testing.T) {
	const input = 0.123456789
	native, err := Ellipk(input)
	if err != nil {
		t.Fatal(err)
	}
	pure, err := em.Ellipk(input)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(native) != math.Float64bits(pure) {
		t.Fatalf("f64: cgo/C %x, Go %x", math.Float64bits(native), math.Float64bits(pure))
	}
	native32, err := EllipkF32(float32(input))
	if err != nil {
		t.Fatal(err)
	}
	pure32, err := em.Ellipk(float32(input))
	if err != nil {
		t.Fatal(err)
	}
	if math.Float32bits(native32) != math.Float32bits(pure32) {
		t.Fatalf("f32: cgo/C %x, Go %x", math.Float32bits(native32), math.Float32bits(pure32))
	}
}
