//go:build cgo && ricemath_capi

package psychrocgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoFile reads the file rel, a path from the repository root (the parent of the folder
// that holds go.mod). Without the file it fails when RICEMATH_REPO_TESTS is 1, else it skips.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	dir, err := os.Getwd()
	if err == nil {
		for {
			if _, statErr := os.Stat(filepath.Join(dir, "go.mod")); statErr == nil {
				data, readErr := os.ReadFile(filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel)))
				if readErr == nil {
					return data
				}
				break
			}
			parent := filepath.Dir(dir)
			if parent == dir {
				break
			}
			dir = parent
		}
	}
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository (RICEMATH_REPO_TESTS=1)", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
	return nil
}
