package qinfo

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	mustOK(t, err)
	return string(data)
}

// Given marked examples, when the guide is checked, then code and output agree exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end\s*// Output:\n((?:\t//[^\n]*\n)+)`).FindAllStringSubmatch(source, -1)
	if len(marked) != 2 {
		t.Fatalf("got %d marked examples with output, want 2", len(marked))
	}
	var outputs []string
	for _, snippet := range marked {
		code := strings.TrimSuffix(strings.TrimPrefix(strings.ReplaceAll(snippet[1], "\n\t", "\n"), "\t"), "\n")
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: missing exact go block: %s", code)
		}
		for _, line := range strings.Split(strings.TrimSpace(snippet[2]), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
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
	doc := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "state_test.go")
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

func docsFirstExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	m := regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end\s*// Output:\n((?:\t//[^\n]*\n)+)`).FindStringSubmatch(source)
	if m == nil {
		t.Fatal("example_test.go: no marked example")
	}
	code = strings.TrimSuffix(m[1], "\n")
	for _, line := range strings.Split(strings.TrimSpace(m[2]), "\n") {
		output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return code, output
}

// Given the guides in go/, when links are read, then files and section anchors resolve.
func TestDocsLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		doc := docsRead(t, name)
		for _, m := range link.FindAllStringSubmatch(doc, -1) {
			target := m[1]
			if strings.HasPrefix(target, "#") {
				if !docsHasAnchor(doc, strings.TrimPrefix(target, "#")) {
					t.Errorf("%s: missing anchor %q", name, target)
				}
				continue
			}
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q must be relative inside go/ or start with https://", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when the top version is read, then it equals Version and the tag form is named.
func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Errorf("CHANGELOG.md: tag go/v%s not named", Version)
	}
}

// Given the text files in go/, when scanned, then none holds a replace line for the module or the old path.
func TestDocsNoReplaceLine(t *testing.T) {
	old := "github.com/ricemath/ricemath-qinfo-rust/go"
	replace := regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/qinfo`)
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" {
			return err
		}
		if !strings.HasSuffix(path, ".go") && !strings.HasSuffix(path, ".md") && path != "go.mod" {
			return nil
		}
		text := docsRead(t, path)
		if strings.Contains(text, old) || replace.MatchString(text) {
			t.Errorf("%s: names a replace line or the old module path", path)
		}
		return nil
	})
	mustOK(t, err)
}

func docsHasAnchor(doc, anchor string) bool {
	for _, match := range regexp.MustCompile(`(?m)^#{1,6} (.+)$`).FindAllStringSubmatch(doc, -1) {
		heading := strings.ToLower(strings.ReplaceAll(match[1], "`", ""))
		if strings.ReplaceAll(heading, " ", "-") == anchor {
			return true
		}
	}
	return false
}
