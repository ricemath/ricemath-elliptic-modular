package ellipticmodular

import (
	"os"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

// Given the guide and marked examples, when compared, then code and output agree line by line.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	pattern := regexp.MustCompile(`(?s)\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)\n}`)
	matches := pattern.FindAllStringSubmatch(string(source), -1)
	if len(matches) != 2 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", len(matches))
	}
	var output []string
	for _, match := range matches {
		code := strings.TrimSuffix(strings.ReplaceAll(match[1], "\n\t", "\n"), "\n")
		code = strings.TrimPrefix(code, "\t")
		if !strings.Contains(string(doc), "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: missing Go block:\n%s", code)
		}
		for _, line := range strings.Split(match[2], "\n") {
			output = append(output, strings.TrimPrefix(line, "\t// "))
		}
	}
	_, after, ok := strings.Cut(string(doc), "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, _, ok := strings.Cut(after, "\n```")
	if !ok {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	lines := strings.Split(actual, "\n")
	if len(lines) != len(output) {
		t.Fatalf("docs/go.md: output has %d lines, want %d", len(lines), len(output))
	}
	prefix := strings.TrimSuffix(string(doc), after)
	first := strings.Count(prefix, "\n") + 1
	for i, want := range output {
		if lines[i] != want {
			t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", first+i, i+1, lines[i], want)
		}
	}
}

// Given the Rust-to-Go map, when the guide is checked, then every Go function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	ports := rustGoPorts()
	if len(ports) != 53 {
		t.Fatalf("function count=%d, want 53", len(ports))
	}
	for rust, port := range ports {
		name := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name = name[strings.LastIndex(name, ".")+1:]
		name, _, _ = strings.Cut(name, "[")
		if !strings.Contains(string(doc), "`"+name+"`") {
			t.Errorf("docs/go.md: missing %s (Rust %s)", name, rust)
		}
	}
}
