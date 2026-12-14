package ellipticmodular

import (
	"io/fs"
	"os"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

// Given the guide and marked examples, when compared, then code and output agree line by line.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := repoFile(t, "docs/go.md")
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
	doc := repoFile(t, "docs/go.md")
	ports := rustGoPorts()
	if len(ports) != 53 {
		t.Fatalf("function count=%d, want 53", len(ports))
	}
	for rust, port := range ports {
		name := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(string(doc), "`"+name+"`") {
			t.Errorf("docs/go.md: missing %s (Rust %s)", name, rust)
		}
	}
}

// firstExample returns the code and output lines of the first marked example.
func firstExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := readHere(t, "example_test.go")
	pattern := regexp.MustCompile(`(?s)\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n(.*?)\n}`)
	match := pattern.FindStringSubmatch(source)
	if match == nil {
		t.Fatal("example_test.go: no marked example")
	}
	code = strings.TrimSuffix(strings.ReplaceAll(match[1], "\n\t", "\n"), "\n")
	code = strings.TrimPrefix(code, "\t")
	for _, line := range strings.Split(match[2], "\n") {
		output = append(output, strings.TrimPrefix(line, "\t// "))
	}
	return code, output
}

func readHere(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given go/README.md, when its headings are read, then the sections are in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	text := readHere(t, "README.md")
	want := []string{
		"# ellipticmodular, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	pos := 0
	for _, heading := range want {
		i := strings.Index(text[pos:], heading+"\n")
		if i < 0 || (i > 0 && text[pos+i-1] != '\n') {
			t.Fatalf("README.md: missing or out of order: %q", heading)
		}
		pos += i + len(heading)
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/elliptic-modular.svg)](https://pkg.go.dev/ricemath.com/elliptic-modular)"
	if !strings.Contains(text, badge) {
		t.Error("README.md: missing badge")
	}
}

// Given go/README.md and the first marked example, when compared, then code and output agree.
func TestReadmeHoldsTheExample(t *testing.T) {
	text := readHere(t, "README.md")
	code, output := firstExample(t)
	_, after, ok := strings.Cut(text, "```go\npackage main\n")
	if !ok {
		t.Fatal("README.md: missing Go program")
	}
	block, _, _ := strings.Cut(after, "\n```")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok || !strings.HasSuffix(body, "\n}") {
		t.Fatal("README.md: missing func main")
	}
	body = strings.TrimSuffix(body, "\n}")
	body = strings.TrimPrefix(strings.ReplaceAll(body, "\n\t", "\n"), "\t")
	if body != code {
		t.Errorf("README.md: Go code differs from example_test.go:\n%s\nwant:\n%s", body, code)
	}
	_, after, ok = strings.Cut(text, "```text\n")
	if !ok {
		t.Fatal("README.md: missing output block")
	}
	actual, _, _ := strings.Cut(after, "\n```")
	lines := strings.Split(actual, "\n")
	first := strings.Count(text[:len(text)-len(after)], "\n") + 1
	if len(lines) != len(output) {
		t.Fatalf("README.md:%d: output has %d lines, want %d", first, len(lines), len(output))
	}
	for i, want := range output {
		if lines[i] != want {
			t.Errorf("README.md:%d: got %q, want %q", first+i, lines[i], want)
		}
	}
}

// Given the guides, when their links are read, then each is a local file or https.
func TestGuideLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		prose := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`").ReplaceAllString(readHere(t, name), "")
		for _, m := range link.FindAllStringSubmatch(prose, -1) {
			target, _, _ := strings.Cut(m[1], "#")
			if target == "" || strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") {
				t.Errorf("%s: link %q is not relative or https", name, m[1])
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, m[1], err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when its top version is read, then it equals Version.
func TestChangelogTopVersion(t *testing.T) {
	text := readHere(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form")
	}
}

// Given the files in go/, when scanned, then none names a replace line for this module.
func TestNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	bad := []string{"replace " + "ricemath.com/elliptic-modular", "github.com/ricemath/ricemath-elliptic-modular-rust" + "/go"}
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		text := readHere(t, e.Name())
		for _, b := range bad {
			if strings.Contains(text, b) {
				t.Errorf("%s: contains %q", e.Name(), b)
			}
		}
	}
}
