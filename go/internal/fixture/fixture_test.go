package fixture

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestLoadAllFixtures(t *testing.T) {
	files, _ := filepath.Glob("../../../tests/data/*.tsv")
	if len(files) < 3 {
		t.Fatalf("found %d fixture files", len(files))
	}
	for _, f := range files {
		rows, err := Rows(f)
		if err != nil || len(rows) == 0 {
			t.Errorf("%s: %d rows, %v", f, len(rows), err)
		}
	}
}

func TestMalformedFixtureNamesFile(t *testing.T) {
	dir := t.TempDir()
	for name, text := range map[string]string{"short.tsv": "a\tb\n1\n", "empty.tsv": ""} {
		p := filepath.Join(dir, name)
		if err := os.WriteFile(p, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := Rows(p); err == nil || !strings.Contains(err.Error(), p) {
			t.Errorf("%s: error %v does not name the file", name, err)
		}
	}
	if _, err := Rows(filepath.Join(dir, "missing.tsv")); err == nil {
		t.Error("a missing file gives no error")
	}
}
