package ellipticmodular

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-elliptic-modular-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-elliptic-modular-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrUnsupported, ErrNoValue, ErrNoConvergence}
	cases := []struct {
		err    error
		target any
		text   string
	}{
		{&InvalidInputError{Name: "m", Reason: "x"}, new(*InvalidInputError), "invalid input m: x"},
		{&UnsupportedError{Name: "q", Reason: "r"}, new(*UnsupportedError), "unsupported input q: r"},
		{&NoValueError{Reason: "r"}, new(*NoValueError), "no value: r"},
		{&NoConvergenceError{Reason: "r"}, new(*NoConvergenceError), "no convergence: r"},
	}
	for i, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatalf("text: %s", tc.err)
			}
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for j, sentinel := range sentinels {
				if errors.Is(wrapped, sentinel) != (i == j) {
					t.Fatalf("Is(%v, %v)", wrapped, sentinel)
				}
			}
			if errors.Is(wrapped, nil) || errors.Is(wrapped, errors.New("unrelated")) {
				t.Fatal("matched unrelated error")
			}
			if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
				t.Fatal("As lost error fields")
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name, header string
		rows         int
	}{
		{"reduce.tsv", "tau tau_im t t_im a b c d r scale k exact error", 44},
		{"reduce_f32.tsv", "tau tau_im t t_im a b c d r scale k exact error", 44},
		{"values.tsv", "function a a_im b b_im o o_im scale k x error", 1605},
		{"values_f32.tsv", "function a a_im b b_im o o_im scale k x error", 1527},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.header)) {
				t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, input := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(input), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", input)
		}
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# skipped\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("table=%v error=%v", table, err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field string
		want  float64
	}{{"1.25", 1.25}, {"inf", math.Inf(1)}, {"-inf", math.Inf(-1)}, {"nan", math.NaN()}} {
		v, ok, err := fixture.Float(tc.field)
		if err != nil || !ok || !(v == tc.want || math.IsNaN(v) && math.IsNaN(tc.want)) {
			t.Fatalf("Float(%q)=%v,%v,%v", tc.field, v, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing scalar")
	}
	if _, _, err := fixture.Float("invalid"); err == nil {
		t.Fatal("invalid scalar accepted")
	}
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list=%v error=%v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,invalid", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list %q accepted", field)
		}
	}
}
