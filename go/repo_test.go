package ellipticmodular

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the repository root: the parent folder of the folder with go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		next := filepath.Dir(dir)
		if next == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = next
	}
}

// repoPath returns the path of a file or folder of the repository, outside go/.
// A missing path is a fault when RICEMATH_REPO_TESTS is 1, else the test skips.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads a file given as a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel)) //nolint:gosec // The test names a repository file.
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir opens a folder given as a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
