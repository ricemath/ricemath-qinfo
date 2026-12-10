//go:build cgo && ricemath_capi

package qinfocgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoRoot is the parent folder of go/ when the tests run in go/cgo.
const repoRoot = "../.."

// repoPath returns the path of a repository file, or skips or fails when it is absent.
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	p := filepath.Join(repoRoot, filepath.FromSlash(rel))
	if _, err := os.Stat(p); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return p
}
