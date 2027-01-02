package constants_test

import (
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readPage(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestPageSections(t *testing.T) {
	page := readPage(t)
	for _, h := range []string{"## Install", "## Example", "## How to read an error", "## Functions", "## Release notes"} {
		if !strings.Contains(page, "\n"+h+"\n") {
			t.Errorf("missing heading %q", h)
		}
	}
	if !strings.HasPrefix(page, "# ricemath-constants for Go\n\n**Languages:** ") || !strings.Contains(page, "\n\nThis library gives") {
		t.Error("the page must start with what the library does")
	}
}

func TestPageListsFunctions(t *testing.T) {
	page := readPage(t)
	for name := range goFunctions(t) {
		if name[0] < 'A' || name[0] > 'Z' || strings.HasPrefix(name, "Test") || strings.HasPrefix(name, "Example") {
			continue
		}
		if !regexp.MustCompile("`" + name + "[`(]").MatchString(page) {
			t.Errorf("page does not name %s", name)
		}
	}
}

func TestPageUserOnly(t *testing.T) {
	page := strings.ToLower(readPage(t))
	for _, w := range []string{"gate", "task", "agent", "plan.md", "tools/", "generated"} {
		if strings.Contains(page, w) {
			t.Errorf("page holds the work word %q", w)
		}
	}
}

func TestPageExampleOutput(t *testing.T) {
	page := readPage(t)
	src, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := parser.ParseFile(token.NewFileSet(), "example_test.go", src, parser.ParseComments); err != nil {
		t.Fatal(err)
	}
	_, out, ok := strings.Cut(string(src), "// Output:\n")
	if !ok {
		t.Fatal("no output in the example")
	}
	for _, line := range strings.Split(strings.TrimSpace(out), "\n") {
		line = strings.TrimPrefix(strings.TrimSpace(line), "// ")
		if line == "}" {
			break
		}
		if !strings.Contains(page, line+"\n") {
			t.Errorf("page lacks the output line %q", line)
		}
	}
}
