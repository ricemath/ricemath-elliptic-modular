package ellipticmodular

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

// runGo builds a throw-away module that uses this checkout and runs main.go in it.
func runGo(t *testing.T, program string) string {
	t.Helper()
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module demo\n\ngo 1.24\n\nrequire ricemath.com/elliptic-modular v0.0.0\n\nre" + "place ricemath.com/elliptic-modular => " + here + "\n"
	for name, body := range map[string]string{"go.mod": mod, "main.go": program} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(body), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, program)
	}
	return strings.TrimRight(string(out), "\n")
}

// Given the example blocks of go/README.md, when each runs, then its output equals the text block after it.
func TestReadmeExamplesRunAndMatch(t *testing.T) {
	text := readHere(t, "README.md")
	pair := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")
	matches := pair.FindAllStringSubmatch(text, -1)
	if len(matches) < 50 {
		t.Fatalf("README.md: got %d example pairs, want at least 50", len(matches))
	}
	var funcs, calls strings.Builder
	var want []string
	for _, m := range matches {
		if strings.HasPrefix(m[1], "package main\n") {
			if got := runGo(t, m[1]+"\n"); got != m[2] {
				t.Errorf("README.md: program printed:\n%s\nwant:\n%s", got, m[2])
			}
			continue
		}
		i := len(want)
		body := "\t" + strings.ReplaceAll(m[1], "\n", "\n\t")
		fmt.Fprintf(&funcs, "func ex%d() {\n%s\n}\n\n", i, body)
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
		want = append(want, m[2])
	}
	program := "package main\n\nimport (\n\t\"fmt\"\n\n\tellipticmodular \"ricemath.com/elliptic-modular\"\n)\n\n" +
		funcs.String() + "func main() {\n" + calls.String() + "}\n"
	parts := regexp.MustCompile(`=== \d+\n`).Split(runGo(t, program)+"\n", -1)[1:]
	if len(parts) != len(want) {
		t.Fatalf("README.md: %d outputs for %d examples", len(parts), len(want))
	}
	for i, w := range want {
		if got := strings.TrimRight(parts[i], "\n"); got != w {
			t.Errorf("README.md: example %d printed:\n%s\nwant:\n%s", i, got, w)
		}
	}
}

// Given go/README.md, when searched, then each function of the Rust-to-Go map has its own section.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	text := readHere(t, "README.md")
	for _, port := range rustGoPorts() {
		name := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(text, "\n### `"+name+"`\n") {
			t.Errorf("README.md: no section for %s", name)
		}
	}
	for _, label := range []string{"**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"} {
		if n := strings.Count(text, label); n < 53 {
			t.Errorf("README.md: %q appears %d times, want at least 53", label, n)
		}
	}
}
