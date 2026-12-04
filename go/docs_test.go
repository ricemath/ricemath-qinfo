package qinfo

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, directory, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(directory), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given marked examples, when the guide is checked, then code and output agree exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "../docs", "go.md")
	source := docsRead(t, ".", "example_test.go")
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var outputs []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := source[fn.Body.Lbrace : fn.Body.Rbrace-1]
		if !strings.Contains(body, "// docs:start") {
			continue
		}
		marked++
		code, rest, found := strings.Cut(strings.SplitN(body, "// docs:start\n", 2)[1], "\t// docs:end")
		if !found {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		code = strings.TrimSuffix(strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t"), "\n")
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: missing exact go block for %s", fn.Name.Name)
		}
		_, output, found := strings.Cut(rest, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", fn.Name.Name)
		}
		for _, line := range strings.Split(strings.TrimSpace(output), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, _, found := strings.Cut(after, "\n```")
	if !found {
		t.Fatal("docs/go.md: unclosed output block")
	}
	docsCompareLines(t, actual, outputs, strings.Count(before+marker, "\n")+1)
}

func docsCompareLines(t *testing.T, actual string, expected []string, firstLine int) {
	t.Helper()
	lines := strings.Split(actual, "\n")
	for i := 0; i < max(len(lines), len(expected)); i++ {
		got, want := "<missing>", "<missing>"
		if i < len(lines) {
			got = lines[i]
		}
		if i < len(expected) {
			want = expected[i]
		}
		if got != want {
			t.Errorf("docs/go.md:%d: got %q, want %q", firstLine+i, got, want)
		}
	}
}

// Given the compiled port map, when the guide is scanned, then every API mapping is documented.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "../docs", "go.md")
	source := docsRead(t, ".", "state_test.go")
	pairs := regexp.MustCompile(`"([a-z_]+)": ([A-Z][A-Za-z]+)\[float64\]`).FindAllStringSubmatch(source, -1)
	if len(pairs) != 54 {
		t.Fatalf("port map has %d functions, want 54", len(pairs))
	}
	for _, pair := range pairs {
		if !strings.Contains(doc, "`"+pair[1]+"`") || !strings.Contains(doc, "`"+pair[2]+"`") {
			t.Errorf("docs/go.md: missing mapping %s to %s", pair[1], pair[2])
		}
	}
}
