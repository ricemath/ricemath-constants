package constants_test

import (
	"bufio"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Limits of the random-input test.
const (
	// randomRelLimit is the relative limit against the Rust result for a double: the limit that the
	// fixture tests of this package use in near (4e-16).
	randomRelLimit = 4e-16
	// randomNativeRelLimit is the relative limit of a form that is calculated in single precision.
	// This package has no such form; the constant names the limit for one that is added later.
	randomNativeRelLimit = 1e-4
)

// outcome is one result: kind 'd' (double), 'f' (single), 'i' (integer), 'u' (two doubles) or 'U' (two singles).
type outcome struct {
	kind byte
	i    int64
	v    [2]float64
}

type randomFunc func(args []int64) (outcome, error)

// bitsOf reads the big-endian hex of a cell such as d:3ff0000000000000.
func bitsOf(kind byte, text string) (float64, error) {
	raw, err := hex.DecodeString(text)
	if err != nil {
		return 0, err
	}
	switch {
	case kind == 'd' && len(raw) == 8:
		return math.Float64frombits(binary.BigEndian.Uint64(raw)), nil
	case kind == 'f' && len(raw) == 4:
		return float64(math.Float32frombits(binary.BigEndian.Uint32(raw))), nil
	}
	return 0, fmt.Errorf("bad bits %q", text)
}

func parseCell(text string) (outcome, error) {
	kind, rest, ok := strings.Cut(text, ":")
	if !ok || kind == "" {
		return outcome{}, fmt.Errorf("bad cell %q", text)
	}
	switch kind {
	case "i":
		n, err := strconv.ParseInt(rest, 10, 64)
		return outcome{kind: 'i', i: n}, err
	case "d", "f":
		v, err := bitsOf(kind[0], rest)
		return outcome{kind: kind[0], v: [2]float64{v}}, err
	case "u":
		a, b, ok := strings.Cut(rest, ",")
		if !ok || len(a) < 3 || len(b) < 3 {
			return outcome{}, fmt.Errorf("bad cell %q", text)
		}
		x, err := bitsOf(a[0], a[2:])
		if err != nil {
			return outcome{}, err
		}
		y, err := bitsOf(b[0], b[2:])
		return outcome{kind: 'u', v: [2]float64{x, y}}, err
	}
	return outcome{}, fmt.Errorf("unknown cell %q", text)
}

func (o outcome) String() string {
	switch o.kind {
	case 'i':
		return strconv.FormatInt(o.i, 10)
	case 'u', 'U':
		return fmt.Sprintf("%.17g, %.17g", o.v[0], o.v[1])
	}
	return strconv.FormatFloat(o.v[0], 'g', 17, 64)
}

// same compares a Go result with the Rust result of the table, within randomRelLimit for doubles.
// A single-precision result must have the same bits.
func same(got, want outcome) bool {
	if want.kind == 'i' {
		return got.kind == 'i' && got.i == want.i
	}
	n := 1
	if want.kind == 'u' {
		n = 2
	}
	for k := 0; k < n; k++ {
		g, w := got.v[k], want.v[k]
		if got.kind == 'f' || got.kind == 'U' || want.kind == 'f' {
			if math.Float32bits(float32(g)) != math.Float32bits(float32(w)) || float64(float32(g)) != g {
				return false
			}
			continue
		}
		if math.Abs(g-w) > randomRelLimit*math.Abs(w) {
			return false
		}
	}
	return true
}

// f32Agrees is true when a single-precision result is the plain result rounded one time.
// A native form gets the relative limit randomNativeRelLimit instead.
func f32Agrees(single, plain float64, native bool) bool {
	if native {
		return math.Abs(single-plain) <= randomNativeRelLimit*math.Abs(plain)
	}
	return math.Float32bits(float32(single)) == math.Float32bits(float32(plain))
}

// plainOf gives the plain function of a form and its results as doubles, or false when the name is plain.
func plainOf(name string, args []int64) (outcome, bool, error) {
	base := strings.TrimSuffix(strings.TrimSuffix(name, "_f32"), "_u")
	if base == name {
		return outcome{}, false, nil
	}
	f, ok := randomFuncs[base]
	if !ok {
		return outcome{}, false, fmt.Errorf("no plain function %q", base)
	}
	o, err := f(args)
	return o, true, err
}

// checkCase runs one table line. It gives "" or the text of the failure.
func checkCase(seed string, line string) (string, bool) {
	cells := strings.Split(line, "\t")
	name := cells[0]
	f, ok := randomFuncs[name]
	if !ok {
		return "", false
	}
	fail := func(inputs []string, got, want any, why string) (string, bool) {
		return fmt.Sprintf("random case failed: %s\nseed %s, function %s, inputs %v\ngo result %v\nrust result %v\nrepeat with RICEMATH_RANDOM_SEED=%s",
			why, seed, name, inputs, got, want, seed), true
	}
	if len(cells) < 2 {
		return fail(nil, "-", "-", "the line has no result")
	}
	inputs := cells[1 : len(cells)-1]
	args := make([]int64, 0, len(inputs))
	for _, in := range inputs {
		o, err := parseCell(in)
		if err != nil || o.kind != 'i' {
			return fail(inputs, "-", "-", "this test reads only integer inputs: "+in)
		}
		args = append(args, o.i)
	}
	want, err := parseCell(cells[len(cells)-1])
	if err != nil {
		return fail(inputs, "-", cells[len(cells)-1], err.Error())
	}
	got, err := f(args)
	if err != nil {
		return fail(inputs, err, want, "the Go function gave an error")
	}
	if !same(got, want) {
		return fail(inputs, got, want, "the Go result differs from the Rust result")
	}
	plain, isForm, err := plainOf(name, args)
	if err != nil {
		return fail(inputs, err, want, "the plain function gave an error")
	}
	if isForm {
		for k := 0; k < 2; k++ {
			if got.kind == 'u' && k == 1 {
				break
			}
			if strings.HasSuffix(name, "_f32") && !f32Agrees(got.v[k], plain.v[k], false) ||
				strings.HasSuffix(name, "_u") && got.v[0] != plain.v[0] {
				return fail(inputs, got, plain, "the form differs from the plain function")
			}
			if got.kind != 'U' && got.kind != 'u' {
				break
			}
		}
	}
	return "", true
}

// runTable checks each line of a table. It gives the failures and the number of cases for this package.
func runTable(path string) (seed string, failures []string, cases int, err error) {
	file, err := os.Open(path)
	if err != nil {
		return "", nil, 0, err
	}
	defer func() { _ = file.Close() }()
	sc := bufio.NewScanner(file)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		line := sc.Text()
		if n, ok := strings.CutPrefix(line, "# seed "); ok {
			seed = strings.TrimSpace(n)
			continue
		}
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		msg, ran := checkCase(seed, line)
		if ran {
			cases++
		}
		if msg != "" {
			failures = append(failures, msg)
		}
	}
	return seed, failures, cases, sc.Err()
}

// TestRandomInputs reads the table of RICEMATH_RANDOM_TABLE and calls each function that this package has.
// With RICEMATH_RANDOM_REQUIRED=1 a missing table or a table with no case for this package is a failure.
func TestRandomInputs(t *testing.T) {
	path := os.Getenv("RICEMATH_RANDOM_TABLE")
	required := os.Getenv("RICEMATH_RANDOM_REQUIRED") == "1"
	if path == "" {
		if required {
			t.Fatal("RICEMATH_RANDOM_REQUIRED=1 but RICEMATH_RANDOM_TABLE is not set")
		}
		t.Log("random input test: RICEMATH_RANDOM_TABLE is not set; nothing to check")
		return
	}
	seed, failures, cases, err := runTable(path)
	if err != nil {
		t.Fatalf("cannot read the random table %s: %v", path, err)
	}
	if seed == "" {
		t.Fatal("the random table has no `# seed N` line")
	}
	if cases == 0 {
		t.Fatalf("the random table has no case for this package (seed %s)", seed)
	}
	for _, f := range failures {
		t.Error(f)
	}
	t.Logf("random input test: seed %s, %d cases, %d failures", seed, cases, len(failures))
}

func TestRandomCaseFailureText(t *testing.T) {
	msg, ran := checkCase("77", "value\ti:5\td:3ff0000000000000")
	if !ran || !strings.Contains(msg, "repeat with RICEMATH_RANDOM_SEED=77") ||
		!strings.Contains(msg, "function value") || !strings.Contains(msg, "inputs [i:5]") {
		t.Errorf("a wrong Rust result must fail with the seed and inputs: ran=%v msg=%q", ran, msg)
	}
	if _, ran := checkCase("77", "no_such_function\ti:1\ti:1"); ran {
		t.Error("a function that this package lacks must not count")
	}
}

func TestRandomTableRequired(t *testing.T) {
	dir := t.TempDir()
	empty := dir + "/empty.tsv"
	if err := os.WriteFile(empty, []byte("# seed 5\nfoo\ti:1\ti:1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	seed, _, cases, err := runTable(empty)
	if err != nil || seed != "5" || cases != 0 {
		t.Errorf("seed %q cases %d err %v", seed, cases, err)
	}
	if _, _, _, err := runTable(dir + "/missing.tsv"); err == nil {
		t.Error("a missing table must be an error")
	}
}
