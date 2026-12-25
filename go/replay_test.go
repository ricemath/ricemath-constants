package constants_test

import (
	"bytes"
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	c "github.com/ricemath/ricemath-constants/go"
	"github.com/ricemath/ricemath-constants/go/internal/fixture"
)

func TestRelationsMatchOracle(t *testing.T) {
	rows, err := fixture.Rows(data + "codata_relations.tsv")
	if err != nil {
		t.Fatal(err)
	}
	seen := 0
	for _, r := range rows {
		if r["kind"] == "derived" {
			continue // a derived relation is computed from the table, not stored in it
		}
		k, err := c.FromKey(r["key"])
		if err != nil {
			continue // a derived quantity that is not a table constant
		}
		want, _ := strconv.ParseFloat(r["expected"], 64)
		near(t, r["key"], must(t, pair(c.Value(k))), want)
		seen++
	}
	if seen < 5 {
		t.Errorf("only %d relation rows were replayed", seen)
	}
}

func TestReplayedErrorsHaveKindAndArgument(t *testing.T) {
	rows, err := fixture.Rows(data + "earlier_years.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if r["kind"] == "value" {
			continue
		}
		k := must(t, pair(c.FromKey(r["key"])))
		from, _ := strconv.Atoi(r["from_year"])
		year, _ := strconv.Atoi(r["year"])
		_, err := c.ChangeInSigma(k, from, year)
		if err == nil {
			continue
		}
		var e *c.Error
		if !errors.Is(err, c.ErrOutOfRange) || !errors.As(err, &e) || (e.Input != "from_year" && e.Input != "to_year") {
			t.Errorf("%s %d->%d: %v", r["key"], from, year, err)
		}
	}
}

func TestGeneratorDeterministic(t *testing.T) {
	if _, err := exec.LookPath("python3"); err != nil {
		t.Fatal("python3 is not installed")
	}
	var first [2]map[string][]byte
	for i := range first {
		dir := t.TempDir()
		cmd := exec.Command("python3", "-I", filepath.Join("..", "tools", "gen_go.py"), "--out", dir)
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("generator: %v\n%s", err, out)
		}
		first[i] = map[string][]byte{}
		for _, n := range []string{"table.go", "named.go"} {
			b, err := os.ReadFile(filepath.Join(dir, n))
			if err != nil {
				t.Fatal(err)
			}
			first[i][n] = b
		}
	}
	for n, b := range first[0] {
		if !bytes.Equal(b, first[1][n]) {
			t.Errorf("%s differs between two runs", n)
		}
		if on, _ := os.ReadFile(n); !bytes.Equal(b, on) {
			t.Errorf("committed %s differs from the generated table", n)
		}
	}
}

func TestDriftMessageNamesTable(t *testing.T) {
	dir := t.TempDir()
	gen := filepath.Join("..", "tools", "gen_go.py")
	if out, err := exec.Command("python3", "-I", gen, "--out", dir).CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	if err := os.WriteFile(filepath.Join(dir, "table.go"), []byte("// drift\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("python3", "-I", gen, "--check", "--out", dir).CombinedOutput()
	if err == nil || !strings.Contains(string(out), "table go/table.go differs") {
		t.Errorf("drift not reported: %v %s", err, out)
	}
}
