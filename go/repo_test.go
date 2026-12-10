package psychro

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod, found upward from the
// test folder. It returns "" when no go.mod is found.
func repoRoot() string {
	dir, err := os.Getwd()
	if err != nil {
		return ""
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// repoMissing fails the test when RICEMATH_REPO_TESTS is 1, else it skips the test.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository (RICEMATH_REPO_TESTS=1)", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// repoDir returns the folder rel, a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}

func TestFixtureCopyEqualsRepositoryFixture(t *testing.T) {
	original, err := fs.ReadFile(repoDir(t, "tests/fixtures"), "measurements.json")
	if err != nil {
		t.Fatal(err)
	}
	copied, err := os.ReadFile("testdata/fixtures/measurements.json")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(original, copied) {
		t.Fatal("go/testdata/fixtures/measurements.json differs from tests/fixtures/measurements.json")
	}
}
