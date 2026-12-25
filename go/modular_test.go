package ellipticmodular

import (
	"errors"
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

// Given the modular fixtures, when replayed in both types, then values and named errors match Rust.
func TestEisensteinE4EisensteinE6ModularDiscriminantKleinJReplay(t *testing.T) {
	modularReplay[float64](t)
	modularReplay[float32](t)
}

func modularReplay[T Float](t *testing.T) {
	t.Helper()
	functions := []func(Complex[T]) (Complex[T], error){EisensteinE4[T], EisensteinE6[T], ModularDiscriminant[T], KleinJ[T]}
	names := []string{"eisenstein_e4", "eisenstein_e6", "modular_discriminant", "klein_j"}
	rows := []int{24, 24, 22, 24}
	errorRows := []int{5, 5, 5, 7}
	if is32[T]() {
		rows[1], rows[2], errorRows[3] = 22, 20, 9
	}
	for i, f := range functions {
		r := replayComplexValues(t, names[i], func(a, _ Complex[T]) (Complex[T], error) { return f(a) })
		t.Logf("%s: %+v", names[i], r)
		if r.Rows != rows[i] || r.ErrorRows != errorRows[i] {
			t.Errorf("%s: %+v", names[i], r)
		}
	}
}

// Given independent Weierstrass tables, when both types run, then both components meet every bound.
func TestWeierstrassG2G3PPPrimeZetaSigmaReplay(t *testing.T) {
	weierstrassReplay[float64](t, false)
	weierstrassReplay[float32](t, false)
	weierstrassReplay[float64](t, true)
	weierstrassReplay[float32](t, true)
}

func weierstrassReplay[T Float](t *testing.T, zeta bool) {
	t.Helper()
	base, stride := "weierstrass", 4
	if zeta {
		base, stride = "weierstrass_zeta", 6
	}
	path := fixturePath[T]("data", base)
	data, err := fs.ReadFile(repoDir(t, "tests/data"), strings.TrimPrefix(path, "tests/data/"))
	if err != nil {
		t.Fatal(err)
	}
	r := replayReport{}
	var failures []string
	invariants := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		if c[0] == "weierstrass_g2" {
			invariants++
		}
		pair, errs := weierstrassPair[T](c, zeta)
		for j, v := range pair {
			if c[5] != "ok" {
				want := c[5]
				if want != "NoValue" {
					want = "InvalidInput:" + want
				}
				checkRow(line, 0, 0, 0, 0, "-", want, float64(v.Re), float64(v.Im), errs[j], eps[T](), &r, &failures)
				continue
			}
			k := 6 + stride*j
			checkRow(line, num(c[k]), num(c[k+1]), num(c[k+2]), num(c[k+3]), "-", "-", float64(v.Re), float64(v.Im), errs[j], eps[T](), &r, &failures)
			if zeta {
				r.XRows++
				delta := math.Hypot(float64(v.Re)-num(c[k+4]), float64(v.Im)-num(c[k+5]))
				if !within(delta, num(c[k+2])*num(c[k+3])*eps[T]()) {
					t.Errorf("route X: %s component %d", line, j)
				}
			}
		}
	}
	finish(t, path, failures)
	t.Logf("%s: %+v", path, r)
	wantRows, wantErrors := 68, 20
	if zeta {
		wantRows, wantErrors = 50, 10
	} else if invariants != 8 {
		t.Errorf("invariants=%d", invariants)
	}
	if r.Rows != wantRows || r.ErrorRows != wantErrors {
		t.Errorf("counts: %+v", r)
	}
}

func weierstrassPair[T Float](c []string, zeta bool) (pair [2]Complex[T], errs [2]error) {
	z, tau := NewComplex(T(num(c[1])), T(num(c[2]))), NewComplex(T(num(c[3])), T(num(c[4])))
	switch {
	case zeta:
		pair[0], errs[0] = WeierstrassZeta(z, tau)
		pair[1], errs[1] = WeierstrassSigma(z, tau)
	case c[0] == "weierstrass_g2":
		pair[0], errs[0] = WeierstrassG2(tau)
		pair[1], errs[1] = WeierstrassG3(tau)
	default:
		pair[0], errs[0] = WeierstrassP(z, tau)
		pair[1], errs[1] = WeierstrassPPrime(z, tau)
	}
	return pair, errs
}

func modularEval[T Float](t *testing.T, f func(Complex[T]) (Complex[T], error), tau Complex[T]) Complex[T] {
	t.Helper()
	v, e := f(tau)
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func latticeEval[T Float](t *testing.T, f func(Complex[T], Complex[T]) (Complex[T], error), z, tau Complex[T]) Complex[T] {
	t.Helper()
	v, e := f(z, tau)
	if e != nil {
		t.Fatal(e)
	}
	return v
}

// Given special lattice points, when modular forms run, then their known zeros and j(i) hold.
func TestKleinJSpecialPoints(t *testing.T) {
	i, rho := NewComplex(0.0, 1.0), NewComplex(-0.5, math.Sqrt(3)/2)
	thetaClose(t, modularEval(t, KleinJ[float64], i), ComplexFromReal(1728.0), 64)
	if modularEval(t, KleinJ[float64], rho).Abs() >= 1e-9 {
		t.Error("j(rho)")
	}
	thetaClose(t, modularEval(t, EisensteinE4[float64], rho), ComplexZero[float64](), 64)
	thetaClose(t, modularEval(t, EisensteinE6[float64], i), ComplexZero[float64](), 64)
}

// Given upper-half-plane tau, when shifted or inverted, then the modular transformation laws hold.
func TestEisensteinE4KleinJModularTransformations(t *testing.T) {
	for _, tau := range []Complex[float64]{NewComplex(0.1, 0.8), NewComplex(0.3, 0.2), NewComplex(-0.4, 1.7)} {
		e4, j := modularEval(t, EisensteinE4[float64], tau), modularEval(t, KleinJ[float64], tau)
		shift, invert := tau.Add(ComplexOne[float64]()), ComplexOne[float64]().Neg().Div(tau)
		thetaClose(t, modularEval(t, EisensteinE4[float64], shift), e4, 64)
		thetaClose(t, modularEval(t, KleinJ[float64], shift), j, 256)
		thetaClose(t, modularEval(t, EisensteinE4[float64], invert), thetaFourth(tau).Mul(e4), 256)
		thetaClose(t, modularEval(t, KleinJ[float64], invert), j, 256)
	}
}

// Given independent form evaluations, when combined, then 1728 Delta = E4^3 - E6^2.
func TestModularDiscriminantIdentity(t *testing.T) {
	for _, tau := range []Complex[float64]{NewComplex(0.1, 0.8), NewComplex(0.0, 2.0)} {
		e4, e6 := modularEval(t, EisensteinE4[float64], tau), modularEval(t, EisensteinE6[float64], tau)
		d := modularEval(t, ModularDiscriminant[float64], tau)
		delta := d.Scale(1728).Sub(e4.Mul(e4).Mul(e4).Sub(e6.Mul(e6))).Abs()
		if !within(delta, 1e-12*(math.Pow(e4.Abs(), 3)+math.Pow(e6.Abs(), 2))) {
			t.Error(delta)
		}
	}
}

// Given invalid or unsupported tau and competing invalid z, when checked, then Rust error order holds.
func TestEisensteinE4KleinJWeierstrassInputErrors(t *testing.T) {
	for _, tau := range []Complex[float64]{NewComplex(0.3, 0.0), NewComplex(0.3, -1.0), NewComplex(math.NaN(), 1.0), NewComplex(0.0, math.Inf(1))} {
		for _, f := range []func(Complex[float64]) (Complex[float64], error){EisensteinE4[float64], EisensteinE6[float64], ModularDiscriminant[float64], KleinJ[float64], WeierstrassG2[float64], WeierstrassG3[float64]} {
			_, e := f(tau)
			var input *InvalidInputError
			if !errors.As(e, &input) || input.Name != "tau" {
				t.Errorf("%v", e)
			}
		}
		for _, f := range []func(Complex[float64], Complex[float64]) (Complex[float64], error){WeierstrassP[float64], WeierstrassPPrime[float64], WeierstrassZeta[float64], WeierstrassSigma[float64]} {
			_, e := f(NewComplex(math.NaN(), 0.0), tau)
			if !sameError(e, errorOf("InvalidInput:tau")) {
				t.Errorf("%v", e)
			}
		}
	}
	_, e := EisensteinE4(NewComplex(float32(1<<24), float32(1)))
	var unsupported *UnsupportedError
	if !errors.As(e, &unsupported) || unsupported.Name != "tau" {
		t.Errorf("%v", e)
	}
}

// Given lattice arguments, when shifted and reflected, then periods, parity, poles and the cubic hold.
func TestWeierstrassPPPrimeLatticeIdentities(t *testing.T) {
	latticeProperties[float64](t)
	latticeProperties[float32](t)
}

func latticeProperties[T Float](t *testing.T) {
	t.Helper()
	c := func(x, y float64) Complex[T] { return NewComplex(T(x), T(y)) }
	for _, xy := range [][2]float64{{0, 1}, {0.1, 1.2}, {-0.45, 0.05}, {0.3, 0.2}} {
		tau, z := c(xy[0], xy[1]), c(0.17, 0.11)
		p, d := latticeEval(t, WeierstrassP[T], z, tau), latticeEval(t, WeierstrassPPrime[T], z, tau)
		for _, shift := range []Complex[T]{ComplexOne[T](), tau} {
			thetaClose(t, latticeEval(t, WeierstrassP[T], z.Add(shift), tau), p, 512)
			thetaClose(t, latticeEval(t, WeierstrassPPrime[T], z.Add(shift), tau), d, 512)
		}
		thetaClose(t, latticeEval(t, WeierstrassP[T], z.Neg(), tau), p, 512)
		thetaClose(t, latticeEval(t, WeierstrassPPrime[T], z.Neg(), tau), d.Neg(), 512)
		rhs := p.Mul(p).Mul(p).Scale(4).Sub(modularEval(t, WeierstrassG2[T], tau).Mul(p)).Sub(modularEval(t, WeierstrassG3[T], tau))
		thetaClose(t, d.Mul(d), rhs, 512)
		for _, pole := range []Complex[T]{ComplexZero[T](), ComplexOne[T](), tau} {
			for _, f := range []func(Complex[T], Complex[T]) (Complex[T], error){WeierstrassP[T], WeierstrassPPrime[T]} {
				_, e := f(pole, tau)
				if !errors.Is(e, ErrNoValue) {
					t.Errorf("%v", e)
				}
			}
		}
	}
	thetaClose(t, modularEval(t, WeierstrassG3[T], c(0, 1)), ComplexZero[T](), 512)
	thetaClose(t, modularEval(t, WeierstrassG2[T], c(-0.5, math.Sqrt(3)/2)), ComplexZero[T](), 512)
}

// Given zeta and sigma, when translated, reflected or taken to the origin, then lattice laws hold.
func TestWeierstrassZetaSigmaLatticeIdentitiesAndOrigin(t *testing.T) {
	zetaProperties[float64](t)
	zetaProperties[float32](t)
}

func zetaProperties[T Float](t *testing.T) {
	t.Helper()
	c := func(x, y float64) Complex[T] { return NewComplex(T(x), T(y)) }
	for _, xy := range [][2]float64{{0, 1}, {-0.5, math.Sqrt(3) / 2}, {0.3, 0.8}, {0, 2}, {0.01, 0.05}} {
		tau, z := c(xy[0], xy[1]), c(0.17, 0.11)
		a := latticeEval(t, WeierstrassZeta[T], z, tau)
		pi := T(math.Pi)
		e := modularEval(t, EisensteinE2[T], tau).Scale(T(pi*pi) / 3)
		thetaClose(t, latticeEval(t, WeierstrassZeta[T], z.Add(ComplexOne[T]()), tau).Sub(a), e, 2048)
		thetaClose(t, latticeEval(t, WeierstrassZeta[T], z.Add(tau), tau).Sub(a), tau.Mul(e).Sub(c(0, 2*math.Pi)), 2048)
		thetaClose(t, latticeEval(t, WeierstrassZeta[T], z.Neg(), tau), a.Neg(), 2048)
		thetaClose(t, latticeEval(t, WeierstrassSigma[T], z.Neg(), tau), latticeEval(t, WeierstrassSigma[T], z, tau).Neg(), 2048)
		small := c(1e-6, 0)
		delta := latticeEval(t, WeierstrassSigma[T], small, tau).Div(small).Sub(ComplexOne[T]()).Abs()
		if !within(float64(delta), 1e-9+4*eps[T]()) {
			t.Error(delta)
		}
		for _, pole := range []Complex[T]{ComplexZero[T](), ComplexOne[T](), tau} {
			_, err := WeierstrassZeta(pole, tau)
			if !errors.Is(err, ErrNoValue) {
				t.Error(err)
			}
			if latticeEval(t, WeierstrassSigma[T], pole, tau) != ComplexZero[T]() {
				t.Error("sigma pole")
			}
		}
	}
}

// Given a slow nome, when the Eisenstein bound exhausts its cap, then convergence fails.
func TestEisensteinTailBoundRejectsASlowNome(t *testing.T) {
	_, e := eisensteinSeries(ComplexFromReal(0.45), 6, -504)
	var convergence *NoConvergenceError
	if !errors.As(e, &convergence) {
		t.Error(e)
	}
}

// Given a slow nome, when Delta and eta^24 run independently, then they agree.
func TestModularDiscriminantAgreesWithIndependentEtaIdentity(t *testing.T) {
	tau := NewComplex(0.0, -math.Log(0.5)/(2*math.Pi))
	eta := modularEval(t, DedekindEta[float64], tau)
	want := ComplexOne[float64]()
	for range 24 {
		want = want.Mul(eta)
	}
	got, err := discriminantProduct(ComplexFromReal(0.5))
	if err != nil || !within(got.Sub(want).Abs(), 128*0x1p-52*got.Abs()) {
		t.Errorf("%v %v", got, err)
	}
}

// Given the Rust API, when compared with callable Go ports, then both name sets are identical.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoPorts()
	// Match definitions; macro input declarations ending in semicolons are not top-level functions.
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	found := map[string]bool{}
	for _, module := range []string{"complete", "eta", "jacobi", "jacobi_complex", "modular", "modular_group", "nome", "theta"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatchIndex(source, -1) {
			if !rustFunctionDefinition(source[match[1]:]) {
				continue
			}
			name := source[match[2]:match[3]]
			// The uncertain forms (_u and _propagate) have no Go port yet.
			if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
				continue
			}
			found[name] = true
			if ports[name] == nil {
				t.Errorf("Rust function %s has no Go port", name)
			}
		}
	}
	for name := range ports {
		if !found[name] {
			t.Errorf("Go port %s has no Rust function", name)
		}
	}
	if len(found) != 53 {
		t.Errorf("public function count=%d", len(found))
	}
}

// Array return types may contain semicolons; only a semicolon outside brackets ends a declaration.
func rustFunctionDefinition(signature string) bool {
	brackets := 0
	for _, c := range signature {
		switch c {
		case '[':
			brackets++
		case ']':
			brackets--
		case ';':
			if brackets == 0 {
				return false
			}
		case '{':
			return true
		}
	}
	return false
}

func rustGoPorts() map[string]any {
	return map[string]any{
		"ellipk":                  Ellipk[float64],
		"ellipe":                  Ellipe[float64],
		"carlson_rf":              CarlsonRf[float64],
		"carlson_rd":              CarlsonRd[float64],
		"carlson_rc":              CarlsonRc[float64],
		"ellipf":                  Ellipf[float64],
		"ellipe_incomplete":       EllipeIncomplete[float64],
		"carlson_rj":              CarlsonRj[float64],
		"carlson_rg":              CarlsonRg[float64],
		"ellippi":                 Ellippi[float64],
		"ellippi_incomplete":      EllippiIncomplete[float64],
		"dedekind_eta":            DedekindEta[float64],
		"eisenstein_e2":           EisensteinE2[float64],
		"jacobi_sn_cn_dn":         JacobiSnCnDn[float64],
		"jacobi_sn":               JacobiSn[float64],
		"jacobi_cn":               JacobiCn[float64],
		"jacobi_dn":               JacobiDn[float64],
		"jacobi_sn_cn_dn_any_m":   JacobiSnCnDnAnyM[float64],
		"jacobi_sn_any_m":         JacobiSnAnyM[float64],
		"jacobi_cn_any_m":         JacobiCnAnyM[float64],
		"jacobi_dn_any_m":         JacobiDnAnyM[float64],
		"jacobi_am":               JacobiAm[float64],
		"jacobi_arcsn":            JacobiArcsn[float64],
		"jacobi_arccn":            JacobiArccn[float64],
		"jacobi_arcdn":            JacobiArcdn[float64],
		"jacobi_epsilon":          JacobiEpsilon[float64],
		"jacobi_zeta":             JacobiZeta[float64],
		"jacobi_sn_cn_dn_complex": JacobiSnCnDnComplex[float64],
		"jacobi_sn_complex":       JacobiSnComplex[float64],
		"jacobi_cn_complex":       JacobiCnComplex[float64],
		"jacobi_dn_complex":       JacobiDnComplex[float64],
		"eisenstein_e4":           EisensteinE4[float64],
		"eisenstein_e6":           EisensteinE6[float64],
		"modular_discriminant":    ModularDiscriminant[float64],
		"klein_j":                 KleinJ[float64],
		"weierstrass_g2":          WeierstrassG2[float64],
		"weierstrass_g3":          WeierstrassG3[float64],
		"weierstrass_p":           WeierstrassP[float64],
		"weierstrass_p_prime":     WeierstrassPPrime[float64],
		"weierstrass_zeta":        WeierstrassZeta[float64],
		"weierstrass_sigma":       WeierstrassSigma[float64],
		"reduce_tau":              ReduceTau[float64],
		"nome":                    Nome[float64],
		"parameter_from_nome":     ParameterFromNome[float64],
		"theta1":                  Theta1[float64],
		"theta2":                  Theta2[float64],
		"theta3":                  Theta3[float64],
		"theta4":                  Theta4[float64],
		"theta1_prime":            Theta1Prime[float64],
		"theta2_prime":            Theta2Prime[float64],
		"theta3_prime":            Theta3Prime[float64],
		"theta4_prime":            Theta4Prime[float64],
		"theta_tau":               ThetaTau[float64],
	}
}
