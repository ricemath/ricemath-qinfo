package qinfo

import (
	"regexp"
	"strings"
	"testing"
)

// Given readme_examples_test.go, when go/README.md is read, then each function section holds the code and the output of its example.
// The Go test runner runs each Example function and compares its printed output with the Output comment.
func TestDocsReadmeExamples(t *testing.T) {
	readme := docsRead(t, "README.md")
	source := docsRead(t, "readme_examples_test.go")
	re := regexp.MustCompile(`(?s)func Example_readme(\w+)\(\) \{\n\t// readme:start\n(.*?)\t// readme:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)\}`)
	found := re.FindAllStringSubmatch(source, -1)
	if len(found) != 54 {
		t.Fatalf("got %d README examples, want 54", len(found))
	}
	for _, m := range found {
		code := strings.ReplaceAll("\n"+strings.TrimSuffix(m[2], "\n"), "\n\t", "\n")[1:]
		lines := strings.Split(strings.TrimSuffix(m[3], "\n"), "\n")
		out := make([]string, 0, len(lines))
		for _, line := range lines {
			out = append(out, strings.TrimPrefix(strings.TrimPrefix(strings.TrimPrefix(line, "\t"), "//"), " "))
		}
		block := "```go\n" + code + "\n```\n\n```text\n" + strings.Join(out, "\n") + "\n```\n"
		_, after, ok := strings.Cut(readme, "### `"+m[1]+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", m[1])
			continue
		}
		section, _, _ := strings.Cut(after, "\n### ")
		if !strings.Contains(section, block) {
			t.Errorf("README.md: the example of %s differs from readme_examples_test.go", m[1])
		}
	}
}
