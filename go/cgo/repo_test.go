//go:build cgo && ricemath_capi

package qinfocgo

import (
	"io/fs"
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

// repoFile reads a file given by a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// repoDir opens a folder given by a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
