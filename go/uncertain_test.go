package ellipticmodular

import (
	"bytes"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type uCase struct {
	n     int
	plain func(a []float64) (float64, error)
	prop  func(v, s []float64, r [][]float64) (Propagated[float64], error)
	u     func(m []Measured[float64]) (Uncertain[float64], error)
}

func f2(f func(a, b float64) (float64, error)) func(a []float64) (float64, error) {
	return func(a []float64) (float64, error) { return f(a[0], a[1]) }
}

//nolint:funlen // one table row for each function
func uCases() map[string]uCase {
	return map[string]uCase{
		"ellipk": {
			1, func(a []float64) (float64, error) { return Ellipk(a[0]) }, EllipkPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllipkU(m[0]) },
		},
		"ellipe": {
			1, func(a []float64) (float64, error) { return Ellipe(a[0]) }, EllipePropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllipeU(m[0]) },
		},
		"ellipf": {
			2, f2(Ellipf[float64]), EllipfPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllipfU(m[0], m[1]) },
		},
		"ellipe_incomplete": {
			2, f2(EllipeIncomplete[float64]), EllipeIncompletePropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllipeIncompleteU(m[0], m[1]) },
		},
		"ellippi": {
			2, f2(Ellippi[float64]), EllippiPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllippiU(m[0], m[1]) },
		},
		"ellippi_incomplete": {
			3, func(a []float64) (float64, error) { return EllippiIncomplete(a[0], a[1], a[2]) },
			EllippiIncompletePropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return EllippiIncompleteU(m[0], m[1], m[2]) },
		},
		"carlson_rf": {
			3, func(a []float64) (float64, error) { return CarlsonRf(a[0], a[1], a[2]) },
			CarlsonRfPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return CarlsonRfU(m[0], m[1], m[2]) },
		},
		"carlson_rd": {
			3, func(a []float64) (float64, error) { return CarlsonRd(a[0], a[1], a[2]) },
			CarlsonRdPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return CarlsonRdU(m[0], m[1], m[2]) },
		},
		"carlson_rc": {
			2, f2(CarlsonRc[float64]), CarlsonRcPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return CarlsonRcU(m[0], m[1]) },
		},
		"carlson_rj": {
			4, func(a []float64) (float64, error) { return CarlsonRj(a[0], a[1], a[2], a[3]) },
			CarlsonRjPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return CarlsonRjU(m[0], m[1], m[2], m[3]) },
		},
		"carlson_rg": {
			3, func(a []float64) (float64, error) { return CarlsonRg(a[0], a[1], a[2]) },
			CarlsonRgPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return CarlsonRgU(m[0], m[1], m[2]) },
		},
		"nome": {
			1, func(a []float64) (float64, error) { return Nome(a[0]) }, NomePropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return NomeU(m[0]) },
		},
		"parameter_from_nome": {
			1, func(a []float64) (float64, error) { return ParameterFromNome(a[0]) },
			ParameterFromNomePropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return ParameterFromNomeU(m[0]) },
		},
		"jacobi_sn": {
			2, f2(JacobiSn[float64]), JacobiSnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiSnU(m[0], m[1]) },
		},
		"jacobi_cn": {
			2, f2(JacobiCn[float64]), JacobiCnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiCnU(m[0], m[1]) },
		},
		"jacobi_dn": {
			2, f2(JacobiDn[float64]), JacobiDnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiDnU(m[0], m[1]) },
		},
		"jacobi_am": {
			2, f2(JacobiAm[float64]), JacobiAmPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiAmU(m[0], m[1]) },
		},
		"jacobi_epsilon": {
			2, f2(JacobiEpsilon[float64]), JacobiEpsilonPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiEpsilonU(m[0], m[1]) },
		},
		"jacobi_zeta": {
			2, f2(JacobiZeta[float64]), JacobiZetaPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiZetaU(m[0], m[1]) },
		},
		"jacobi_sn_any_m": {
			2, f2(JacobiSnAnyM[float64]), JacobiSnAnyMPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiSnAnyMU(m[0], m[1]) },
		},
		"jacobi_cn_any_m": {
			2, f2(JacobiCnAnyM[float64]), JacobiCnAnyMPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiCnAnyMU(m[0], m[1]) },
		},
		"jacobi_dn_any_m": {
			2, f2(JacobiDnAnyM[float64]), JacobiDnAnyMPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiDnAnyMU(m[0], m[1]) },
		},
		"jacobi_arcsn": {
			2, f2(JacobiArcsn[float64]), JacobiArcsnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiArcsnU(m[0], m[1]) },
		},
		"jacobi_arccn": {
			2, f2(JacobiArccn[float64]), JacobiArccnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiArccnU(m[0], m[1]) },
		},
		"jacobi_arcdn": {
			2, f2(JacobiArcdn[float64]), JacobiArcdnPropagate[float64],
			func(m []Measured[float64]) (Uncertain[float64], error) { return JacobiArcdnU(m[0], m[1]) },
		},
	}
}

func TestUncertainReferenceReplay(t *testing.T) {
	text, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	cases := uCases()
	sdAll := []float64{0.002, 0.004, 0.006, 0.008}
	seen := map[string]bool{}
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		cs, ok := cases[c[0]]
		if !ok {
			t.Fatalf("unknown function %s", c[0])
		}
		a, want := parseRef(c, cs.n, sdAll)
		plain, err := cs.plain(a)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		p, err := cs.prop(a, sdAll[:cs.n], nil)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
			t.Errorf("%s: value bits differ", line)
		}
		if !(math.Abs(p.Output.StdDev-want) <= 1e-9*want) {
			t.Errorf("%s: std_dev %v reference %v", line, p.Output.StdDev, want)
		}
		m := make([]Measured[float64], cs.n)
		for i := range m {
			m[i] = Measured[float64]{Value: a[i], StdDev: sdAll[i]}
		}
		u, err := cs.u(m)
		if err != nil || math.Float64bits(u.Value) != math.Float64bits(plain) {
			t.Errorf("%s: U form %v %v", line, u, err)
		}
		seen[c[0]] = true
		rows++
	}
	if len(seen) != len(cases) || rows < 100 {
		t.Errorf("replayed %d rows of %d functions, want %d functions", rows, len(seen), len(cases))
	}
}

func TestUncertainReferenceCopiesEqual(t *testing.T) {
	repo, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("module used alone: no repository copy")
	}
	mod, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(repo, mod) {
		t.Error("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainRules(t *testing.T) {
	// exact input: std_dev 0
	r, err := EllipkU(Exact(0.5))
	if err != nil || r.StdDev != 0 || r.Warning != nil {
		t.Errorf("exact: %v %v", r, err)
	}
	// bad std_dev names the input and errors.As reads it
	_, err = EllipkU(Measured[float64]{0.5, -1})
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "m" || !errors.Is(err, ErrBadStdDev) {
		t.Errorf("negative std_dev: %v", err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		if _, err = EllipkU(Measured[float64]{0.5, bad}); !errors.Is(err, ErrBadStdDev) {
			t.Errorf("std_dev %v: %v", bad, err)
		}
	}
	// near_limit: full result and a warning that names the input
	r, err = EllipkU(Measured[float64]{0.99, 0.01})
	if err != nil || r.Warning == nil || r.Warning.Input != "m" ||
		!strings.Contains(r.String(), "near_limit: m") {
		t.Errorf("near_limit: %v %v", r, err)
	}
	// a nominal value outside the range is the plain error
	var in *InvalidInputError
	if _, err = JacobiSnU(Exact(0.5), Measured[float64]{1.5, 0.1}); !errors.As(err, &in) {
		t.Errorf("range error: %v", err)
	}
	testUncertainCorrelation(t)
}

func testUncertainCorrelation(t *testing.T) {
	t.Helper()
	// correlation matrix: identity equals nil; full correlation adds the terms
	v, s := []float64{0.7, 0.3}, []float64{0.01, 0.02}
	a, _ := JacobiSnPropagate(v, s, nil)
	b, err := JacobiSnPropagate(v, s, [][]float64{{1, 0}, {0, 1}})
	if err != nil || a.Output.StdDev != b.Output.StdDev {
		t.Errorf("identity matrix: %v %v", err, b)
	}
	c, err := JacobiSnPropagate(v, s, [][]float64{{1, 1}, {1, 1}})
	want := math.Abs(a.Gradient[0]*s[0] + a.Gradient[1]*s[1])
	if err != nil || math.Abs(c.Output.StdDev-want) > 1e-12 {
		t.Errorf("full correlation: %v vs %v (%v)", c.Output.StdDev, want, err)
	}
	if _, err = JacobiSnPropagate(v, s, [][]float64{{1, 2}, {2, 1}}); !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("bad matrix: %v", err)
	}
}

func TestUncertainTripleAndFloat32(t *testing.T) {
	// triple form
	sn, cn, dn, err := JacobiSnCnDnU(Measured[float64]{0.7, 0.01}, Measured[float64]{0.3, 0.02})
	if err != nil || sn.Err != nil || cn.Err != nil || dn.Err != nil || !(sn.StdDev > 0) {
		t.Errorf("triple: %v %v %v %v", sn, cn, dn, err)
	}
	// float32 works
	f, err := NomeU(Measured[float32]{0.3, 0.01})
	if err != nil || !(f.StdDev > 0) {
		t.Errorf("float32: %v %v", f, err)
	}
	// unavailable output: NaN with the reason
	un := unavailableOutput[float64](unavail("x"))
	if !math.IsNaN(un.Value) || !errors.Is(un.Err, ErrUnavailable) || !strings.Contains(un.String(), "unavailable: x") {
		t.Errorf("unavailable output: %v", un)
	}
}

func parseRef(c []string, n int, sd []float64) (a []float64, want float64) {
	a = make([]float64, n)
	for i := 0; i < n; i++ {
		a[i], _ = strconv.ParseFloat(c[1+i], 64)
		g, _ := strconv.ParseFloat(c[5+i], 64)
		want += (g * sd[i]) * (g * sd[i])
	}
	return a, math.Sqrt(want)
}

func ExampleEllipkU() {
	plain, _ := Ellipk(0.5)
	r, err := EllipkU(Measured[float64]{Value: 0.5, StdDev: 0.01})
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.10g\n", plain)
	fmt.Printf("uncertain: %.10g +/- %.4g\n", r.Value, r.StdDev)
	near, _ := EllipkU(Measured[float64]{Value: 0.99, StdDev: 0.01})
	fmt.Println(near.Warning)
	// Output:
	// plain: 1.854074677
	// uncertain: 1.854074677 +/- 0.008472
	// near_limit: m
}
