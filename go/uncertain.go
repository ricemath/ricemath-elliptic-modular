package ellipticmodular

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a value with a standard deviation: one input of a U function.
// StdDev 0 is an exact input. StdDev has the unit of Value.
type Measured[T Float] struct{ Value, StdDev T }

// Exact makes a Measured with StdDev 0.
func Exact[T Float](v T) Measured[T] { return Measured[T]{Value: v} }

// Warning is a note on a result that is not a failure.
type Warning struct{ Kind, Input string }

// WarnNearLimit is the Kind of a near_limit warning.
const WarnNearLimit = "near_limit"

// String returns "near_limit: <input>".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a value with its standard deviation. Warning is nil when there
// is none. An output that is unavailable has NaN in Value and StdDev and the
// reason in Err.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// String shows the value, the standard deviation and the warning or the reason.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return "NaN +/- NaN (" + u.Err.Error() + ")"
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate form: the output and its gradient
// (the partial derivatives in the order of the inputs).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// ErrBadStdDev, ErrBadCorrelation and ErrUnavailable identify the errors of
// an uncertain call through errors.Is.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports a std_dev that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError reports an output that has no uncertain value.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

const corrTol = 1e-12

func unavail(reason string) error { return &UnavailableError{Reason: reason} }

func unavailableOutput[T Float](err error) Uncertain[T] {
	nan := T(math.NaN())
	return Uncertain[T]{Value: nan, StdDev: nan, Err: err}
}

func toF64[T Float](v []T) []float64 {
	a := make([]float64, len(v))
	for i, x := range v {
		a[i] = float64(x)
	}
	return a
}

func matF64[T Float](r [][]T) [][]float64 {
	if r == nil {
		return nil
	}
	a := make([][]float64, len(r))
	for i := range r {
		a[i] = toF64(r[i])
	}
	return a
}

// checkCorrelation checks a matrix of size n: symmetric, unit diagonal, positive semidefinite.
func checkCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	a := make([][]float64, n)
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
		a[i] = make([]float64, n)
		for j, x := range r[i] {
			if math.IsNaN(x) || math.IsInf(x, 0) {
				return bad("has a value that is infinite or NaN")
			}
			a[i][j] = x
		}
	}
	for i := 0; i < n; i++ {
		if math.Abs(a[i][i]-1) > corrTol {
			return bad("has a diagonal value other than 1")
		}
		for j := 0; j < i; j++ {
			if math.Abs(a[i][j]-a[j][i]) > corrTol {
				return bad("is not symmetric")
			}
		}
	}
	for j := 0; j < n; j++ {
		d := a[j][j]
		for k := 0; k < j; k++ {
			d -= a[j][k] * a[j][k]
		}
		if d < -corrTol {
			return bad("is not positive semidefinite")
		}
		zero := d <= corrTol
		p := 0.0
		if !zero {
			p = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := a[i][j]
			for k := 0; k < j; k++ {
				s -= a[i][k] * a[j][k]
			}
			if zero && math.Abs(s) > corrTol {
				return bad("is not positive semidefinite")
			}
			if zero {
				a[i][j] = 0
			} else {
				a[i][j] = s / p
			}
		}
		a[j][j] = p
	}
	return nil
}

// propagateStdDev computes sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); r nil is the identity.
func propagateStdDev(g, u []float64, r [][]float64) (float64, error) {
	n := len(g)
	w := make([]float64, n)
	for i := range w {
		if !(u[i] >= 0 && !math.IsInf(u[i], 0)) {
			return 0, &BadStdDevError{}
		}
		if u[i] > 0 {
			if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
				return 0, unavail("the gradient of an input with a std_dev is not finite")
			}
			w[i] = g[i] * u[i]
		}
	}
	sum := 0.0
	for i := range w {
		for j := range w {
			c := 0.0
			switch {
			case r != nil:
				c = r[i][j]
			case i == j:
				c = 1
			}
			if c != 0 {
				sum += w[i] * w[j] * c
			}
		}
	}
	if sum < 0 {
		sum = 0
	}
	s := math.Sqrt(sum)
	if math.IsNaN(s) || math.IsInf(s, 0) {
		return 0, unavail("the std_dev is not finite")
	}
	return s, nil
}

// nearLimit returns the near_limit warning when nominal +/- 2 std_dev leaves [lo, hi].
// A nominal value outside the range is an error.
func nearLimit(input string, nominal, sd, lo, hi float64) (*Warning, error) {
	if !(nominal >= lo && nominal <= hi) {
		return nil, &InvalidInputError{Name: input, Reason: "outside the domain of the function"}
	}
	return near64(input, nominal, sd, lo, hi), nil
}

func near64(input string, nominal, sd, lo, hi float64) *Warning {
	if nominal-2*sd < lo || nominal+2*sd > hi {
		return &Warning{Kind: WarnNearLimit, Input: input}
	}
	return nil
}

// seamResult decides what a seam does: a corner gives the std_dev u+s, a jump an error.
func seamResult(input string, s, u float64) (std, scale float64, w *Warning, err error) {
	s = math.Abs(s)
	if !(!math.IsNaN(s) && !math.IsInf(s, 0) && !math.IsInf(u, 0) && !math.IsNaN(u) && s <= 0.01*u) {
		return 0, 0, nil, unavail("the value jumps across a seam")
	}
	scale = 1
	if u > 0 {
		scale = (u + s) / u
	}
	return u + s, scale, &Warning{Kind: WarnNearLimit, Input: input}, nil
}

func slopeReason(input string) string {
	switch input {
	case "m", "n", "phi", "x", "y", "z", "p", "u":
		return "input `" + input + "` has no finite single derivative"
	}
	return "an input has no finite single derivative"
}

func stepFloor(v float64) float64 { return 64 * 0x1p-52 * (1 + math.Abs(v)) }

func finite64(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

func checkSds(names []string, sds []float64) error {
	for i, sd := range sds {
		if !(sd >= 0 && finite64(sd)) {
			return &BadStdDevError{Input: names[i]}
		}
	}
	return nil
}

func checkLens[T Float](n int, v, s []T) error {
	if len(v) != n || len(s) != n {
		return &InvalidInputError{Name: "inputs", Reason: fmt.Sprintf("need %d values and %d std_devs", n, n)}
	}
	return nil
}

// seamStep is a place where the formula changes: the step of the value across it.
type seamStep struct {
	name string
	s    float64
}

// parts holds what the std_dev of one output needs.
type parts struct {
	names []string
	upper []float64
	vals  []float64
	sds   []float64
	grad  []float64
	steps []seamStep
}

type assembled struct {
	std     float64
	grad    []float64
	warning *Warning
}

func screen(p *parts, strict bool) (*Warning, error) {
	var warning *Warning
	for i := range p.names {
		if warning == nil && p.vals[i]+2*p.sds[i] > p.upper[i] {
			warning = &Warning{Kind: WarnNearLimit, Input: p.names[i]}
		}
		if (strict || p.sds[i] > 0) && !finite64(p.grad[i]) {
			return nil, unavail(slopeReason(p.names[i]))
		}
	}
	return warning, nil
}

func assemble(p *parts, corr [][]float64, strict bool) (assembled, error) {
	n := len(p.names)
	warning, err := screen(p, strict)
	if err != nil {
		return assembled{}, err
	}
	if corr != nil {
		if err = checkCorrelation(corr, n); err != nil {
			return assembled{}, err
		}
	}
	g := make([]float64, n)
	for i := range g {
		g[i] = p.grad[i]
		if p.sds[i] == 0 && !finite64(g[i]) {
			g[i] = 0
		}
	}
	base, err := propagateStdDev(g, p.sds, corr)
	if err != nil {
		return assembled{}, err
	}
	total := 0.0
	for _, st := range p.steps {
		_, _, w, e := seamResult(st.name, st.s, base)
		if e != nil {
			return assembled{}, e
		}
		total += math.Abs(st.s)
		if warning == nil {
			warning = w
		}
	}
	std, scale := base, 1.0
	if total > 0 && base > 0 {
		std, scale = base+total, (base+total)/base
	}
	for i := range g {
		g[i] *= scale
	}
	return assembled{std: std, grad: g, warning: warning}, nil
}

// toPropagated rounds once to T and checks that the results are finite in T.
func toPropagated[T Float](plain T, a assembled) (Propagated[T], error) {
	grad := make([]T, len(a.grad))
	for i, gi := range a.grad {
		grad[i] = T(gi)
		if !isFinite(grad[i]) && finite64(gi) {
			return Propagated[T]{}, unavail("the gradient is not finite in this type")
		}
	}
	std := T(a.std)
	if !isFinite(std) {
		return Propagated[T]{}, unavail("the std_dev is not finite")
	}
	return Propagated[T]{Output: Uncertain[T]{Value: plain, StdDev: std, Warning: a.warning}, Gradient: grad}, nil
}

// one runs a single-output U function from its Measured inputs.
func oneOutput[T Float](f func(v, s []T, r [][]T) (Propagated[T], error), in ...Measured[T]) (Uncertain[T], error) {
	v := make([]T, len(in))
	s := make([]T, len(in))
	for i, m := range in {
		v[i], s[i] = m.Value, m.StdDev
	}
	p, err := f(v, s, nil)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Output, nil
}

func splitMeasured[T Float](in ...Measured[T]) (v, s []T) {
	v = make([]T, len(in))
	s = make([]T, len(in))
	for i, m := range in {
		v[i], s[i] = m.Value, m.StdDev
	}
	return v, s
}

// uOne runs the Propagate form with the non-strict rule of a U function:
// an input with std_dev 0 does not need a finite slope.
func uOne[T Float](f func(v, s []T, r [][]T) (Propagated[T], error), in ...Measured[T]) (Uncertain[T], error) {
	return oneOutput(f, in...)
}
