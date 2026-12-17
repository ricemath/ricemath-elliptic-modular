package ellipticmodular

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given each function example of go/README.md, when the examples run as one program, then each printed result equals the block after it.
func TestReadmeFunctionExamplesRun(t *testing.T) {
	if testing.Short() {
		t.Skip("runs go run")
	}
	text := readHere(t, "README.md")
	pair := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")
	var prog strings.Builder
	prog.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tellipticmodular \"ricemath.com/elliptic-modular\"\n)\n\n")
	prog.WriteString("var _ = errors.New\n\nfunc main() {\n")
	var want []string
	for _, m := range pair.FindAllStringSubmatch(text, -1) {
		if strings.HasPrefix(m[1], "package main") {
			continue
		}
		fmt.Fprintf(&prog, "\tfunc() {\n%s\n\t}()\n\tfmt.Println(\"--end--\")\n", m[1])
		want = append(want, m[2])
	}
	prog.WriteString("}\n")
	if len(want) < 50 {
		t.Fatalf("README.md: found %d function examples, want at least 50", len(want))
	}
	dir, err := os.MkdirTemp(".", "readmecheck")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Errorf("remove %s: %v", dir, rmErr)
		}
	}()
	err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(prog.String()), 0o600)
	if err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+dir).CombinedOutput() //nolint:gosec // dir is made by MkdirTemp in this test
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	got := strings.Split(strings.TrimSuffix(string(out), "--end--\n"), "--end--\n")
	if len(got) != len(want) {
		t.Fatalf("got %d outputs, want %d", len(got), len(want))
	}
	for i := range want {
		if strings.TrimSpace(got[i]) != strings.TrimSpace(want[i]) {
			t.Errorf("example %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
}
