package constants_test

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

var rustFn = regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z][a-z0-9_]*)`)

func pascalName(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

// rustFunctions lists the public top-level functions of the crate sources, as Go names.
func rustFunctions(t *testing.T) []string {
	t.Helper()
	files, _ := filepath.Glob("../src/*.rs")
	var out []string
	for _, f := range files {
		b, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range rustFn.FindAllStringSubmatch(string(b), -1) {
			out = append(out, pascalName(m[1]))
		}
	}
	sort.Strings(out)
	return out
}

func goFunctions(t *testing.T) map[string]bool {
	t.Helper()
	files, _ := filepath.Glob("*.go")
	have := map[string]bool{}
	for _, f := range files {
		af, err := parser.ParseFile(token.NewFileSet(), f, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, d := range af.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil {
				have[fd.Name.Name] = true
			}
		}
	}
	return have
}

// missingFunctions gives the Rust functions with no Go function and no reason line in the page.
// A reason line in the page reads "- `Name`: reason".
func missingFunctions(rust []string, have map[string]bool, page string) []string {
	var out []string
	for _, n := range rust {
		if have[n] || strings.Contains(page, "- `"+n+"`: ") {
			continue
		}
		out = append(out, n)
	}
	return out
}

func TestCoverageComplete(t *testing.T) {
	rust := rustFunctions(t)
	if len(rust) < 20 {
		t.Fatalf("found only %d Rust functions", len(rust))
	}
	page, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	if m := missingFunctions(rust, goFunctions(t), string(page)); len(m) > 0 {
		t.Errorf("Rust functions with no Go function and no reason on go/README.md: %v", m)
	}
}

func TestCoverageMissingFails(t *testing.T) {
	have := map[string]bool{"Value": true}
	rust := []string{"Value", "NoTwin", "Explained"}
	page := "- `Explained`: it needs a Rust-only type\n"
	m := missingFunctions(rust, have, page)
	if len(m) != 1 || m[0] != "NoTwin" {
		t.Errorf("got %v, want [NoTwin]", m)
	}
}
