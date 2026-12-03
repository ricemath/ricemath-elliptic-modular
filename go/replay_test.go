package ellipticmodular

import (
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-elliptic-modular-rust/go/internal/fixture"
)

// replayReporter permits rejection tests to inspect the single aggregated error.
type replayReporter interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}
type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

func num(field string) float64 {
	v, e := strconv.ParseFloat(field, 64)
	if e != nil {
		panic(fmt.Sprintf("bad number %q: %v", field, e))
	}
	return v
}

func opt(field string) (float64, bool) {
	if field == "-" {
		return 0, false
	}
	return num(field), true
}
func within(err, bound float64) bool { return err <= bound } // NaN must fail.
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func finish(t replayReporter, file string, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func inputName(name string) string {
	switch name {
	case "m", "u", "z", "q", "tau", "x", "y", "p", "n", "phi":
		return name
	default:
		panic("unknown input name " + name)
	}
}

func errorOf(field string) error {
	if field == "NoValue" {
		return &NoValueError{Reason: "fixture"}
	}
	kind, name, ok := strings.Cut(field, ":")
	if ok {
		switch kind {
		case "InvalidInput":
			return &InvalidInputError{Name: inputName(name), Reason: "fixture"}
		case "Unsupported":
			return &UnsupportedError{Name: inputName(name), Reason: "fixture"}
		}
	}
	panic("unknown error field " + field)
}

// sameError compares the variant and input name; reasons are deliberately free.
func sameError(got, want error) bool {
	switch w := want.(type) {
	case *NoValueError:
		_, ok := got.(*NoValueError)
		return ok
	case *InvalidInputError:
		g, ok := got.(*InvalidInputError)
		return ok && g.Name == w.Name
	case *UnsupportedError:
		g, ok := got.(*UnsupportedError)
		return ok && g.Name == w.Name
	default:
		return false
	}
}
func arg[T Float](field string) T { v, _ := opt(field); return T(v) }
func fixturePath[T Float](dir, base string) string {
	if is32[T]() {
		base += "_f32"
	}
	return "../tests/" + dir + "/" + base + ".tsv"
}

// checkRow enforces O: |y-o|<=k*eps*scale and X: |y-x|<=bound+|x-o|.
// Complex error is the modulus; route X compares the real part only, as in Rust.
func checkRow(at string, o, oi, scale, k float64, x string, want string, y, yi float64, err error, e float64, r *replayReport, failures *[]string) {
	r.Rows++
	if want != "-" {
		r.ErrorRows++
		if !sameError(err, errorOf(want)) {
			*failures = append(*failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
		}
		return
	}
	if err != nil {
		*failures = append(*failures, fmt.Sprintf("%s: unexpected error %v", at, err))
		return
	}
	unit := e * scale
	bound := k * unit
	delta := math.Hypot(y-o, yi-oi)
	if unit > 0 {
		r.Worst = math.Max(r.Worst, delta/unit)
	}
	if !within(delta, bound) {
		*failures = append(*failures, fmt.Sprintf("%s: route O: got (%g,%g), oracle (%g,%g), error %g, bound %g", at, y, yi, o, oi, delta, bound))
	}
	if xv, ok := opt(x); ok {
		r.XRows++
		if !within(math.Abs(y-xv), bound+math.Abs(xv-o)) {
			*failures = append(*failures, fmt.Sprintf("%s: route X: got %g, scipy %g", at, y, xv))
		}
	}
}

// replayValues supplies arguments rounded to T and collects every failed row.
func replayValues[T Float](t replayReporter, function string, realInputs bool, f func(Complex[T], Complex[T]) (Complex[T], error)) replayReport {
	path := fixturePath[T]("fixtures", "values")
	table, e := fixture.Read(path)
	if e != nil {
		panic(e)
	}
	col := func(r []string, n string) string {
		i := table.Col(n)
		if i < 0 {
			panic("missing column " + n)
		}
		return r[i]
	}
	r := replayReport{}
	var failures []string
	for _, row := range table.Rows {
		if col(row, "function") != function {
			continue
		}
		if realInputs && (col(row, "a_im") != "-" || col(row, "b_im") != "-") {
			failures = append(failures, function+" is not a function of real inputs")
			continue
		}
		a := NewComplex(arg[T](col(row, "a")), arg[T](col(row, "a_im")))
		b := NewComplex(arg[T](col(row, "b")), arg[T](col(row, "b_im")))
		y, err := f(a, b)
		at := fmt.Sprintf("%s %s a=%v b=%v", path, function, a, b)
		checkRow(at, float64(arg[float64](col(row, "o"))), float64(arg[float64](col(row, "o_im"))), float64(arg[float64](col(row, "scale"))), float64(arg[float64](col(row, "k"))), col(row, "x"), col(row, "error"), float64(y.Re), float64(y.Im), err, eps[T](), &r, &failures)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, path, failures)
	t.Logf("%s %s: %+v", path, function, r)
	return r
}

// replayReal accepts one or two real inputs; a missing second argument is zero.
func replayReal[T Float](t replayReporter, name string, f func(T, T) (T, error)) replayReport {
	return replayValues(t, name, true, func(a, b Complex[T]) (Complex[T], error) { v, e := f(a.Re, b.Re); return ComplexFromReal(v), e })
}

// replayComplexValues accepts complex inputs; real or absent parts become zero.
func replayComplexValues[T Float](t replayReporter, name string, f func(Complex[T], Complex[T]) (Complex[T], error)) replayReport {
	return replayValues(t, name, false, f)
}

// replayData handles the headerless Carlson/incomplete tables, including short
// error rows. Their route X bound is 1e-9*scale, and only applies to float64.
func replayData[T Float](t replayReporter, base string, arity int, functions map[string]func([]T) (T, error)) replayReport {
	path := fixturePath[T]("data", base)
	data, e := os.ReadFile(path)
	if e != nil {
		panic(e)
	}
	report := replayReport{}
	var failures []string
	counts := map[string]int{}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		f, ok := functions[r[0]]
		if !ok {
			panic("unknown function " + r[0])
		}
		a := make([]T, arity)
		for i := range a {
			a[i] = T(num(r[i+1]))
		}
		y, err := f(a)
		status := r[arity+1]
		report.Rows++
		counts[r[0]]++
		if status != "ok" {
			report.ErrorRows++
			want := status
			if want != "NoValue" {
				want = "InvalidInput:" + want
			}
			if !sameError(err, errorOf(want)) {
				failures = append(failures, fmt.Sprintf("%s: got %v", line, err))
			}
			continue
		}
		o, scale, k := num(r[arity+2]), num(r[arity+3]), num(r[arity+4])
		unit := scale * eps[T]()
		delta := math.Abs(float64(y) - o)
		if unit > 0 {
			report.Worst = math.Max(report.Worst, delta/unit)
		}
		if err != nil || !within(delta, k*unit) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %g, error %v", line, y, err))
		}
		x := num(r[arity+5])
		if !is32[T]() && isFinite(x) {
			report.XRows++
			if !within(math.Abs(float64(y)-x), 1e-9*scale) {
				failures = append(failures, fmt.Sprintf("%s: route X: got %g", line, y))
			}
		}
	}
	for name := range functions {
		if counts[name] == 0 {
			failures = append(failures, "no rows of "+name)
		}
	}
	finish(t, path, failures)
	t.Logf("%s: %+v", path, report)
	return report
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}
func (c *replayCapture) Logf(string, ...any) {}

// Given a perturbed result, NaN, wrong error name, or missing function, replay rejects it.
func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40, math.NaN()} {
		c := &replayCapture{}
		replayReal(c, "ellipk", func(a, b float64) (float64, error) { v, e := Ellipk(a); return v * factor, e })
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatalf("factor %g: %v", factor, c.messages)
		}
	}
	c := &replayCapture{}
	replayReal(c, "missing", func(a, b float64) (float64, error) { return a, nil })
	if len(c.messages) != 1 || !strings.Contains(c.messages[0], "no rows") {
		t.Fatal(c.messages)
	}
	c = &replayCapture{}
	replayReal(c, "ellipk", func(a, b float64) (float64, error) { return 0, &InvalidInputError{Name: "u"} })
	if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
		t.Fatal(c.messages)
	}
}
