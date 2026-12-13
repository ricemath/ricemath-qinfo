package qinfo

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"testing"
)

// Given go/README.md, when the headings are read, then the sections are in the required order.
func TestDocsReadmeSections(t *testing.T) {
	readme := docsRead(t, "README.md")
	want := []string{"# qinfo, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}
	pos := 0
	for _, heading := range want {
		i := strings.Index(readme[pos:], heading+"\n")
		if i < 0 || (i > 0 && readme[pos+i-1] != '\n') {
			t.Fatalf("README.md: heading %q missing or out of order", heading)
		}
		pos += i + len(heading)
	}
	if !strings.Contains(readme, "**Languages:** ") || !strings.HasSuffix(strings.TrimSpace(readme), "<!-- user-page -->") {
		t.Error("README.md: Languages line or footer missing")
	}
}

// Given go/README.md, when each function of the port map is searched, then it has a section with all parts.
func TestDocsReadmeFunctionSections(t *testing.T) {
	readme := docsRead(t, "README.md")
	source := docsRead(t, "state_test.go")
	pairs := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)\[float64\]`).FindAllStringSubmatch(source, -1)
	sections := map[string]string{}
	for _, part := range regexp.MustCompile(`(?m)^### `).Split(readme, -1)[1:] {
		head, body, _ := strings.Cut(part, "\n")
		sections[strings.Trim(head, "`")] = body
	}
	labels := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "| Name | Type | Unit | Meaning | Limits |", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for _, pair := range pairs {
		body, ok := sections[pair[2]]
		if !ok {
			t.Errorf("README.md: no section for %s", pair[2])
			continue
		}
		for _, label := range labels {
			if !strings.Contains(body, label) {
				t.Errorf("README.md: section %s has no %s", pair[2], label)
			}
		}
	}
}

func docsGoTool() string {
	if path, err := exec.LookPath("go"); err == nil {
		return path
	}
	return filepath.Join(runtime.GOROOT(), "bin", "go")
}

func docsRun(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	here, err := filepath.Abs(".")
	mustOK(t, err)
	mod := "module run\n\ngo 1.24\n\nrequire ricemath.com/qinfo v0.0.0\n\nreplace ricemath.com/qinfo => " + here + "\n"
	mustOK(t, os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600))
	mustOK(t, os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600))
	cmd := exec.Command(docsGoTool(), "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "CGO_ENABLED=0")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// Given the example blocks of go/README.md, when each is run, then its output equals the text block after it.
func TestDocsReadmeExamplesRun(t *testing.T) {
	readme := docsRead(t, "README.md")
	pairs := regexp.MustCompile("(?s)```go\n([^`]*?)\n```\n\n```text\n([^`]*?)\n```").FindAllStringSubmatch(readme, -1)
	blocks := regexp.MustCompile("(?ms)^```go\n(.*?)^```$").FindAllStringSubmatch(readme, -1)
	if len(blocks) != len(pairs)+1 {
		t.Fatal("README.md: each example needs an adjacent output block; only the import line stands alone")
	}
	if len(pairs) != 54+2 {
		t.Fatalf("README.md: %d example pairs, want 56", len(pairs))
	}
	var funcs, calls strings.Builder
	var wants []string
	for _, pair := range pairs {
		code, want := pair[1], pair[2]
		if strings.HasPrefix(code, "package main") {
			if got := strings.TrimSpace(docsRun(t, code+"\n")); got != want {
				t.Errorf("README.md: program output %q, want %q", got, want)
			}
			continue
		}
		n := strconv.Itoa(len(wants))
		funcs.WriteString("func ex" + n + "() {\n" + code + "\n}\n\n")
		calls.WriteString("\tfmt.Println(\"=== " + n + "\")\n\tex" + n + "()\n")
		wants = append(wants, want)
	}
	program := "package main\n\nimport (\n\t\"fmt\"\n\n\tqinfo \"ricemath.com/qinfo\"\n)\n\n" + funcs.String() + "func main() {\n" + calls.String() + "}\n"
	chunks := strings.Split(docsRun(t, program), "=== ")[1:]
	if len(chunks) != len(wants) {
		t.Fatalf("got %d outputs, want %d", len(chunks), len(wants))
	}
	for i, chunk := range chunks {
		_, got, _ := strings.Cut(chunk, "\n")
		if strings.TrimSpace(got) != wants[i] {
			t.Errorf("README.md: example %d printed %q, page shows %q", i, strings.TrimSpace(got), wants[i])
		}
	}
}

// Given go/README.md, when the quick start is compared, then its first program is the marked example.
func TestDocsReadmeHoldsTheExample(t *testing.T) {
	readme := docsRead(t, "README.md")
	code, output := docsFirstExample(t)
	_, rest, ok := strings.Cut(readme, "package main\n")
	if !ok {
		t.Fatal("README.md: no program")
	}
	block, rest, _ := strings.Cut(rest, "\n```")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: no func main")
	}
	body = strings.ReplaceAll(strings.TrimPrefix(strings.TrimSuffix(body, "\n}"), "\t"), "\n\t", "\n")
	want := strings.ReplaceAll(strings.TrimPrefix(code, "\t"), "\n\t", "\n")
	if body != want {
		t.Errorf("README.md: program differs from example_test.go:\n got %q\nwant %q", body, want)
	}
	_, after, _ := strings.Cut(rest, "```text\n")
	actual, _, _ := strings.Cut(after, "\n```")
	if actual != strings.Join(output, "\n") {
		t.Errorf("README.md: output %q, want %q", actual, strings.Join(output, "\n"))
	}
}

// Given the Go page, when release and precision facts are read, then they describe this package.
func TestDocsReadmeUserFacts(t *testing.T) {
	readme := docsRead(t, "README.md")
	for _, text := range []string{
		"go get` does not work", "go mod edit -require ricemath.com/qinfo@v0.0.0",
		"largest error", "float32", "float64", "### Unreleased",
	} {
		if !strings.Contains(readme, text) {
			t.Errorf("README.md: missing user fact %q", text)
		}
	}
	if strings.Contains(readme, "**Rust 0.1.1") {
		t.Error("README.md: Rust release is not a Go release")
	}
}

// Given public Go signatures, when the page is read, then each calculation has its exact call.
func TestDocsReadmeSignatures(t *testing.T) {
	readme := docsRead(t, "README.md")
	files, err := filepath.Glob("*.go")
	mustOK(t, err)
	signature := regexp.MustCompile(`(?m)^func ([A-Z][A-Za-z]+)\[T Float\].*? \{`)
	count := 0
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") || file == "complex.go" {
			continue
		}
		for _, match := range signature.FindAllStringSubmatch(docsRead(t, file), -1) {
			call := strings.TrimSuffix(match[0], " {")
			if !strings.Contains(readme, "**Call:** `"+call+"`") {
				t.Errorf("README.md: missing exact signature %s", call)
			}
			count++
		}
	}
	if count != 54 {
		t.Fatalf("checked %d signatures, want 54", count)
	}
}

// Given Bures reference rows in both precisions, when replayed, then the page reports the measured maximum.
func TestDocsReadmeAccuracy(t *testing.T) {
	docsBuresAccuracy[float64](t, "float64")
	docsBuresAccuracy[float32](t, "float32")
}

func docsBuresAccuracy[T Float](t *testing.T, name string) {
	t.Helper()
	r := replay(t, replayPath[T](), "bures_distance", func(_ string, i []int, a []T) ([]T, error) {
		d := i[0]
		left, right := split(a, 2*d*d)
		return scalarResult(BuresDistance(d, cm(left), cm(right), zeros[T](4*d*d)))
	})
	want := fmt.Sprintf("| `%s` | %.6g |", name, r.worst)
	if !strings.Contains(docsRead(t, "README.md"), want) {
		t.Errorf("README.md: missing measured accuracy %s", want)
	}
}
