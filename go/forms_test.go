package constants_test

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	c "ricemath.com/constants"
)

func TestF32NamedFormsMatchPlain(t *testing.T) {
	pairs := []struct {
		plain func() (float64, error)
		form  func() (float32, error)
	}{
		{c.SpeedOfLight, c.SpeedOfLightF32}, {c.Planck, c.PlanckF32}, {c.Boltzmann, c.BoltzmannF32},
		{c.Faraday, c.FaradayF32}, {c.Gravitation, c.GravitationF32}, {c.ElectronMass, c.ElectronMassF32},
	}
	for i, p := range pairs {
		want := must(t, pair(p.plain()))
		got := must(t, pair(p.form()))
		if got != float32(want) {
			t.Errorf("pair %d: got %v, want %v", i, got, float32(want))
		}
	}
}

func TestF32YearForms(t *testing.T) {
	v := must(t, pair(c.ValueInF32(c.ConstPlanck, 2014)))
	w := must(t, pair(c.ValueIn(c.ConstPlanck, 2014)))
	if v != float32(w) {
		t.Errorf("ValueInF32 %v, want %v", v, float32(w))
	}
	m := must(t, pair(c.MeasuredInF32(c.ConstPlanck, 2014)))
	mw := must(t, pair(c.MeasuredIn(c.ConstPlanck, 2014)))
	if m.Value != float32(mw.Value) || m.StdDev != float32(mw.StdDev) {
		t.Errorf("MeasuredInF32 %v, want %v", m, mw)
	}
	s := must(t, pair(c.ChangeInSigmaF32(c.ConstPlanck, 2010, 2014)))
	sw := must(t, pair(c.ChangeInSigma(c.ConstPlanck, 2010, 2014)))
	if s != float32(sw) {
		t.Errorf("ChangeInSigmaF32 %v, want %v", s, float32(sw))
	}
	// A constant that is exact in fromYear gives the error of the plain function.
	if _, err := c.ChangeInSigmaF32(c.ConstSpeedOfLight, 2010, 2014); !errors.Is(err, c.ErrOutOfRange) {
		t.Errorf("exact constant: got %v", err)
	}
	if _, err := c.ValueInF32(c.ConstPlanck, 1999); !errors.Is(err, c.ErrOutOfRange) {
		t.Errorf("bad year: got %v", err)
	}
}

func TestF32ResultAboveRange(t *testing.T) {
	_, err := c.Single(1e300)
	var e *c.Error
	if !errors.As(err, &e) || e.Kind != c.ErrOutOfRange || e.Input != "result" {
		t.Errorf("1e300: got %v", err)
	}
	if v, err := c.Single(math.MaxFloat32); err != nil || v != math.MaxFloat32 {
		t.Errorf("MaxFloat32: got %v %v", v, err)
	}
	if v, err := c.Single(9007199254740993); err != nil || v != float32(9007199254740992) {
		t.Errorf("2^53+1: got %v %v", v, err)
	}
	if v, err := c.Single(1e-300); err != nil || v != 0 {
		t.Errorf("tiny: got %v %v", v, err)
	}
}

// TestF32FormsOfHeader: each `_f32` function of the C header has its Go form, or the page gives a reason.
func TestF32FormsOfHeader(t *testing.T) {
	header, err := os.ReadFile("../capi/include/ricemath_constants.h")
	if err != nil {
		t.Log("the C header is not here; the form coverage is not checked")
		return
	}
	page, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	names := regexp.MustCompile(`rm_constants_([a-z0-9_]+)_f32\(`).FindAllStringSubmatch(string(header), -1)
	if len(names) < 23 {
		t.Fatalf("found only %d forms in the header", len(names))
	}
	have := goFunctions(t)
	if missing := missingFunctions(nil, have, string(page)); missing != nil {
		t.Fatal(missing)
	}
	for _, m := range names {
		go_ := pascalName(m[1]) + "F32"
		if !have[go_] && !strings.Contains(string(page), "- `"+go_+"`: ") {
			t.Errorf("the header has %s_f32, go/ has no %s and the page gives no reason", m[1], go_)
		}
	}
}
