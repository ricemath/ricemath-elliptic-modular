//go:build cgo

package ellipticmodularcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	em "github.com/ricemath/ricemath-elliptic-modular-rust/go"
	"github.com/ricemath/ricemath-elliptic-modular-rust/go/internal/fixture"
)

type pair struct{ native, pure any }

func ports() map[string]pair {
	return map[string]pair{
		"ellipk":                  {Ellipk, em.Ellipk[float64]},
		"ellipe":                  {Ellipe, em.Ellipe[float64]},
		"nome":                    {Nome, em.Nome[float64]},
		"parameter_from_nome":     {ParameterFromNome, em.ParameterFromNome[float64]},
		"jacobi_sn":               {JacobiSn, em.JacobiSn[float64]},
		"jacobi_cn":               {JacobiCn, em.JacobiCn[float64]},
		"jacobi_dn":               {JacobiDn, em.JacobiDn[float64]},
		"jacobi_am":               {JacobiAm, em.JacobiAm[float64]},
		"jacobi_sn_cn_dn":         {JacobiSnCnDn, em.JacobiSnCnDn[float64]},
		"jacobi_sn_complex":       {JacobiSnComplex, em.JacobiSnComplex[float64]},
		"jacobi_cn_complex":       {JacobiCnComplex, em.JacobiCnComplex[float64]},
		"jacobi_dn_complex":       {JacobiDnComplex, em.JacobiDnComplex[float64]},
		"jacobi_sn_cn_dn_complex": {JacobiSnCnDnComplex, em.JacobiSnCnDnComplex[float64]},
		"theta1":                  {Theta1, em.Theta1[float64]},
		"theta2":                  {Theta2, em.Theta2[float64]},
		"theta3":                  {Theta3, em.Theta3[float64]},
		"theta4":                  {Theta4, em.Theta4[float64]},
		"dedekind_eta":            {DedekindEta, em.DedekindEta[float64]},
		"eisenstein_e4":           {EisensteinE4, em.EisensteinE4[float64]},
		"eisenstein_e6":           {EisensteinE6, em.EisensteinE6[float64]},
		"modular_discriminant":    {ModularDiscriminant, em.ModularDiscriminant[float64]},
		"klein_j":                 {KleinJ, em.KleinJ[float64]},
		"weierstrass_g2":          {WeierstrassG2, em.WeierstrassG2[float64]},
		"weierstrass_g3":          {WeierstrassG3, em.WeierstrassG3[float64]},
		"weierstrass_p":           {WeierstrassP, em.WeierstrassP[float64]},
		"weierstrass_p_prime":     {WeierstrassPPrime, em.WeierstrassPPrime[float64]},
		"reduce_tau":              {ReduceTau, em.ReduceTau[float64]},
		"carlson_rf":              {CarlsonRf, em.CarlsonRf[float64]},
		"carlson_rd":              {CarlsonRd, em.CarlsonRd[float64]},
		"carlson_rc":              {CarlsonRc, em.CarlsonRc[float64]},
		"ellipf":                  {Ellipf, em.Ellipf[float64]},
		"ellipe_incomplete":       {EllipeIncomplete, em.EllipeIncomplete[float64]},
		"carlson_rj":              {CarlsonRj, em.CarlsonRj[float64]},
		"carlson_rg":              {CarlsonRg, em.CarlsonRg[float64]},
		"ellippi":                 {Ellippi, em.Ellippi[float64]},
		"ellippi_incomplete":      {EllippiIncomplete, em.EllippiIncomplete[float64]},
		"jacobi_sn_cn_dn_any_m":   {JacobiSnCnDnAnyM, em.JacobiSnCnDnAnyM[float64]},
		"jacobi_sn_any_m":         {JacobiSnAnyM, em.JacobiSnAnyM[float64]},
		"jacobi_cn_any_m":         {JacobiCnAnyM, em.JacobiCnAnyM[float64]},
		"jacobi_dn_any_m":         {JacobiDnAnyM, em.JacobiDnAnyM[float64]},
		"jacobi_arcsn":            {JacobiArcsn, em.JacobiArcsn[float64]},
		"jacobi_arccn":            {JacobiArccn, em.JacobiArccn[float64]},
		"jacobi_arcdn":            {JacobiArcdn, em.JacobiArcdn[float64]},
		"jacobi_epsilon":          {JacobiEpsilon, em.JacobiEpsilon[float64]},
		"jacobi_zeta":             {JacobiZeta, em.JacobiZeta[float64]},
	}
}

func portsF32() map[string]pair {
	return map[string]pair{
		"ellipk":                  {EllipkF32, em.Ellipk[float32]},
		"ellipe":                  {EllipeF32, em.Ellipe[float32]},
		"nome":                    {NomeF32, em.Nome[float32]},
		"parameter_from_nome":     {ParameterFromNomeF32, em.ParameterFromNome[float32]},
		"jacobi_sn":               {JacobiSnF32, em.JacobiSn[float32]},
		"jacobi_cn":               {JacobiCnF32, em.JacobiCn[float32]},
		"jacobi_dn":               {JacobiDnF32, em.JacobiDn[float32]},
		"jacobi_am":               {JacobiAmF32, em.JacobiAm[float32]},
		"jacobi_sn_cn_dn":         {JacobiSnCnDnF32, em.JacobiSnCnDn[float32]},
		"jacobi_sn_complex":       {JacobiSnComplexF32, em.JacobiSnComplex[float32]},
		"jacobi_cn_complex":       {JacobiCnComplexF32, em.JacobiCnComplex[float32]},
		"jacobi_dn_complex":       {JacobiDnComplexF32, em.JacobiDnComplex[float32]},
		"jacobi_sn_cn_dn_complex": {JacobiSnCnDnComplexF32, em.JacobiSnCnDnComplex[float32]},
		"theta1":                  {Theta1F32, em.Theta1[float32]},
		"theta2":                  {Theta2F32, em.Theta2[float32]},
		"theta3":                  {Theta3F32, em.Theta3[float32]},
		"theta4":                  {Theta4F32, em.Theta4[float32]},
		"dedekind_eta":            {DedekindEtaF32, em.DedekindEta[float32]},
		"eisenstein_e4":           {EisensteinE4F32, em.EisensteinE4[float32]},
		"eisenstein_e6":           {EisensteinE6F32, em.EisensteinE6[float32]},
		"modular_discriminant":    {ModularDiscriminantF32, em.ModularDiscriminant[float32]},
		"klein_j":                 {KleinJF32, em.KleinJ[float32]},
		"weierstrass_g2":          {WeierstrassG2F32, em.WeierstrassG2[float32]},
		"weierstrass_g3":          {WeierstrassG3F32, em.WeierstrassG3[float32]},
		"weierstrass_p":           {WeierstrassPF32, em.WeierstrassP[float32]},
		"weierstrass_p_prime":     {WeierstrassPPrimeF32, em.WeierstrassPPrime[float32]},
		"reduce_tau":              {ReduceTauF32, em.ReduceTau[float32]},
		"carlson_rf":              {CarlsonRfF32, em.CarlsonRf[float32]},
		"carlson_rd":              {CarlsonRdF32, em.CarlsonRd[float32]},
		"carlson_rc":              {CarlsonRcF32, em.CarlsonRc[float32]},
		"ellipf":                  {EllipfF32, em.Ellipf[float32]},
		"ellipe_incomplete":       {EllipeIncompleteF32, em.EllipeIncomplete[float32]},
		"carlson_rj":              {CarlsonRjF32, em.CarlsonRj[float32]},
		"carlson_rg":              {CarlsonRgF32, em.CarlsonRg[float32]},
		"ellippi":                 {EllippiF32, em.Ellippi[float32]},
		"ellippi_incomplete":      {EllippiIncompleteF32, em.EllippiIncomplete[float32]},
		"jacobi_sn_cn_dn_any_m":   {JacobiSnCnDnAnyMF32, em.JacobiSnCnDnAnyM[float32]},
		"jacobi_sn_any_m":         {JacobiSnAnyMF32, em.JacobiSnAnyM[float32]},
		"jacobi_cn_any_m":         {JacobiCnAnyMF32, em.JacobiCnAnyM[float32]},
		"jacobi_dn_any_m":         {JacobiDnAnyMF32, em.JacobiDnAnyM[float32]},
		"jacobi_arcsn":            {JacobiArcsnF32, em.JacobiArcsn[float32]},
		"jacobi_arccn":            {JacobiArccnF32, em.JacobiArccn[float32]},
		"jacobi_arcdn":            {JacobiArcdnF32, em.JacobiArcdn[float32]},
		"jacobi_epsilon":          {JacobiEpsilonF32, em.JacobiEpsilon[float32]},
		"jacobi_zeta":             {JacobiZetaF32, em.JacobiZeta[float32]},
	}
}

func number(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

func table(t testing.TB, name string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../../tests/fixtures/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func invoke(fn any, a, b em.Complex[float64]) ([]float64, error) {
	f := reflect.ValueOf(fn)
	args := make([]reflect.Value, f.Type().NumIn())
	for i := range args {
		z := a
		if i > 0 {
			z = b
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
		return nil, e.(error)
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
	}{{"", ports(), 0x1p-52}, {"_f32", portsF32(), 0x1p-23}} {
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
	for _, registry := range []map[string]pair{ports(), portsF32()} {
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
				x, y := a, b
				if i == 0 {
					x.Re = math.NaN()
				} else {
					y.Re = math.NaN()
				}
				_, ne = invoke(p.native, x, y)
				_, ge = invoke(p.pure, x, y)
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
	b.Helper()
	data := table(b, "values")
	for _, row := range data.Rows {
		if row[data.Col("function")] == name && row[data.Col("error")] == "-" {
			return em.NewComplex(number(row[data.Col("a")]), number(row[data.Col("a_im")]))
		}
	}
	b.Fatal("missing good row")
	return em.Complex[float64]{}
}

func BenchmarkEisensteinE4Go(b *testing.B) {
	z := firstInput(b, "eisenstein_e4")
	b.ResetTimer()
	for range b.N {
		if _, err := em.EisensteinE4(z); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEisensteinE4Cgo(b *testing.B) {
	z := firstInput(b, "eisenstein_e4")
	b.ResetTimer()
	for range b.N {
		if _, err := EisensteinE4(z); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEllipkGo(b *testing.B) {
	z := firstInput(b, "ellipk")
	b.ResetTimer()
	for range b.N {
		if _, err := em.Ellipk(z.Re); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkEllipkCgo(b *testing.B) {
	z := firstInput(b, "ellipk")
	b.ResetTimer()
	for range b.N {
		if _, err := Ellipk(z.Re); err != nil {
			b.Fatal(err)
		}
	}
}
