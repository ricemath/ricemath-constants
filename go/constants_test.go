package constants_test

import (
	"errors"
	"go/parser"
	"go/token"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	c "github.com/ricemath/ricemath-constants/go"
	"github.com/ricemath/ricemath-constants/go/internal/fixture"
)

const data = "../tests/data/"

func near(t *testing.T, what string, got, want float64) {
	t.Helper()
	if want == 0 {
		if got != 0 {
			t.Errorf("%s: got %v, want 0", what, got)
		}
		return
	}
	if math.Abs(got-want) > 4e-16*math.Abs(want) {
		t.Errorf("%s: got %v, want %v", what, got, want)
	}
}

type result[T any] struct {
	v   T
	err error
}

func pair[T any](v T, err error) result[T] { return result[T]{v, err} }

func must[T any](t *testing.T, r result[T]) T {
	t.Helper()
	if r.err != nil {
		t.Fatal(r.err)
	}
	return r.v
}

func TestModuleHeader(t *testing.T) {
	b, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	text := string(b)
	if !strings.Contains(text, "module github.com/ricemath/ricemath-constants/go\n") || !strings.Contains(text, "\ngo 1.24\n") {
		t.Errorf("go.mod header is wrong:\n%s", text)
	}
}

func TestStdlibOnly(t *testing.T) {
	files, _ := filepath.Glob("*.go")
	inner, _ := filepath.Glob("internal/*/*.go")
	for _, f := range append(files, inner...) {
		af, err := parser.ParseFile(token.NewFileSet(), f, nil, parser.ImportsOnly)
		if err != nil {
			t.Fatal(err)
		}
		for _, imp := range af.Imports {
			p, _ := strconv.Unquote(imp.Path.Value)
			own := strings.HasPrefix(p, "github.com/ricemath/ricemath-constants/go")
			if p == "C" || (!own && strings.Contains(strings.Split(p, "/")[0], ".")) {
				t.Errorf("%s imports %s", f, p)
			}
		}
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	// A compile-time list: each of the Rust functions is a Go function that gives a value and an error.
	_ = []any{
		c.Value, c.Uncertainty, c.RelativeUncertainty, c.Unit, c.IsExact, c.Measured, c.Name, c.Key,
		c.Find, c.FromKey, c.Search, c.List, c.CodataYear, c.Years, c.ValueIn, c.MeasuredIn, c.IsExactIn,
		c.ChangeInSigma, c.SpeedOfLight, c.SpeedOfLightU, c.Planck, c.PlanckU,
	}
}

func TestNamedConstantsMatchOracle(t *testing.T) {
	rows, err := fixture.Rows(data + "named_constants.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(rows) < 20 {
		t.Fatalf("only %d rows", len(rows))
	}
	for _, r := range rows {
		k, err := c.FromKey(r["key"])
		if err != nil {
			t.Fatal(err)
		}
		want, _ := strconv.ParseFloat(r["expected"], 64)
		wantU, _ := strconv.ParseFloat(r["uncertainty"], 64)
		v := must(t, pair(c.Value(k)))
		u := must(t, pair(c.Uncertainty(k)))
		near(t, r["key"], v, want)
		near(t, r["key"]+" uncertainty", u, wantU)
	}
	v := must(t, pair(c.SpeedOfLight()))
	if v != 299792458 {
		t.Errorf("SpeedOfLight = %v", v)
	}
	m := must(t, pair(c.ElectronMassU()))
	if m.StdDev <= 0 || m.Value < 9.1e-31 {
		t.Errorf("ElectronMassU = %+v", m)
	}
}

func TestEarlierYearsMatchOracle(t *testing.T) {
	rows, err := fixture.Rows(data + "earlier_years.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		k := must(t, pair(c.FromKey(r["key"])))
		year, _ := strconv.Atoi(r["year"])
		want, _ := strconv.ParseFloat(r["expected"], 64)
		if r["kind"] == "value" {
			near(t, r["key"]+" "+r["year"], must(t, pair(c.ValueIn(k, year))), want)
			wantU, _ := strconv.ParseFloat(r["uncertainty"], 64)
			m := must(t, pair(c.MeasuredIn(k, year)))
			near(t, r["key"]+" u", m.StdDev, wantU)
			if ex := must(t, pair(c.IsExactIn(k, year))); ex != (wantU == 0) {
				t.Errorf("%s %d exact = %v", r["key"], year, ex)
			}
			continue
		}
		from, _ := strconv.Atoi(r["from_year"])
		got, err := c.ChangeInSigma(k, from, year)
		if err != nil {
			if !errors.Is(err, c.ErrOutOfRange) {
				t.Errorf("%s: %v", r["key"], err)
			}
			continue
		}
		// Each f64 has a relative error below 1.2e-16; the difference is divided by the uncertainty.
		m0 := must(t, pair(c.MeasuredIn(k, from)))
		if math.Abs(got-want) > 3e-16*math.Abs(m0.Value)/m0.StdDev+1e-12*math.Abs(want) {
			t.Errorf("sigma %s %d->%d: got %v, want %v", r["key"], from, year, got, want)
		}
	}
}

func TestErrorIs(t *testing.T) {
	_, e1 := c.Find("no such constant")
	_, e2 := c.FromKey("Planck")
	_, e3 := c.ValueIn(c.ConstPlanck, 2018)
	_, e4 := c.Value(c.Constant(-1))
	_, e5 := c.Value(c.Constant(100000))
	for _, tc := range []struct {
		err  error
		kind error
	}{{e1, c.ErrNotFound}, {e2, c.ErrNotFound}, {e3, c.ErrOutOfRange}, {e4, c.ErrOutOfRange}, {e5, c.ErrOutOfRange}} {
		if !errors.Is(tc.err, tc.kind) {
			t.Errorf("%v is not %v", tc.err, tc.kind)
		}
	}
	if errors.Is(e1, c.ErrOutOfRange) {
		t.Error("kinds are mixed")
	}
}

func TestErrorAsHasArgumentName(t *testing.T) {
	cases := []struct {
		err   error
		input string
	}{
		{second(c.Find("zzz")), "text"},
		{second(c.FromKey("")), "key_text"},
		{second(c.ValueIn(c.ConstPlanck, 0)), "year"},
		{second(c.ChangeInSigma(c.ConstPlanck, 2022, 2010)), "from_year"},
		{second(c.ChangeInSigma(c.ConstElectronMass, 2022, 1999)), "to_year"},
		{second(c.Unit(c.Constant(-5))), "c"},
	}
	for _, tc := range cases {
		var e *c.Error
		if !errors.As(tc.err, &e) {
			t.Fatalf("%v is not *Error", tc.err)
		}
		if e.Input != tc.input || e.Kind == nil || e.Rule == "" {
			t.Errorf("got %+v, want input %q", e, tc.input)
		}
	}
}

func second[T any](_ T, err error) error { return err }

func TestEdgeCases(t *testing.T) {
	// Exact constants have no uncertainty; a constant with a measured value has one.
	if !must(t, pair(c.IsExact(c.ConstBoltzmannConstant))) || must(t, pair(c.IsExact(c.ConstElectronMass))) {
		t.Error("exact flags are wrong")
	}
	if r := must(t, pair(c.RelativeUncertainty(c.ConstPlanck))); r != 0 {
		t.Errorf("relative uncertainty of an exact constant is %v", r)
	}
	if r := must(t, pair(c.RelativeUncertainty(c.ConstFineStructureConstant))); r < 1e-10 || r > 2e-10 {
		t.Errorf("relative uncertainty of alpha is %v", r)
	}
	// Find is not case-sensitive, FromKey is. An empty text matches nothing.
	if got := must(t, pair(c.Find("SPEED_OF_LIGHT"))); got != c.ConstSpeedOfLight {
		t.Error("Find ignores case")
	}
	if got := must(t, pair(c.Find("c"))); got != c.ConstSpeedOfLight {
		t.Error("symbol c")
	}
	if _, err := c.Find(""); !errors.Is(err, c.ErrNotFound) {
		t.Errorf("empty text: %v", err)
	}
	// List, Search and the years.
	all := must(t, pair(c.List()))
	if len(all) < 200 || all[0] != c.ConstSpeedOfLight {
		t.Errorf("list has %d", len(all))
	}
	var none []c.Constant
	if n := must(t, pair(c.Search("mass", none))); n != 0 {
		t.Errorf("empty buffer got %d", n)
	}
	out := make([]c.Constant, 3)
	if n := must(t, pair(c.Search("MASS", out))); n != 3 {
		t.Errorf("full buffer got %d", n)
	}
	if n := must(t, pair(c.Search("", make([]c.Constant, 1000)))); n != len(all) {
		t.Errorf("empty text finds %d of %d", n, len(all))
	}
	if y := must(t, pair(c.CodataYear())); y != 2022 {
		t.Error(y)
	}
	if ys := must(t, pair(c.Years())); len(ys) != 3 || ys[0] != 2010 || ys[2] != 2022 {
		t.Error(ys)
	}
	// The same year gives a change of zero for a measured constant.
	if s := must(t, pair(c.ChangeInSigma(c.ConstElectronMass, 2022, 2022))); s != 0 {
		t.Errorf("same year: %v", s)
	}
	// Large and negative years are refused.
	for _, y := range []int{-1, 1 << 40, 2018} {
		if _, err := c.ValueIn(c.ConstPlanck, y); !errors.Is(err, c.ErrOutOfRange) {
			t.Errorf("year %d: %v", y, err)
		}
	}
	// No value is NaN or infinite.
	for _, k := range all {
		v, u := must(t, pair(c.Value(k))), must(t, pair(c.Uncertainty(k)))
		if math.IsNaN(v) || math.IsInf(v, 0) || math.IsNaN(u) || math.IsInf(u, 0) || u < 0 {
			t.Errorf("constant %d has %v +/- %v", k, v, u)
		}
	}
}
