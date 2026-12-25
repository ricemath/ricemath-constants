// Package constants gives the recommended values of the fundamental physical constants (CODATA),
// each with its standard uncertainty, its unit and a flag that says if it is exact.
//
// Every function gives a value and an error. A rejected input gives an *Error that carries its
// kind (ErrNotFound, ErrAmbiguous or ErrOutOfRange, found with errors.Is) and the name of the
// argument (found with errors.As).
package constants

import (
	"errors"
	"fmt"
	"strings"
)

// The kinds of error. Use errors.Is to test for one.
var (
	ErrNotFinite  = errors.New("not finite")
	ErrOutOfRange = errors.New("out of range")
	ErrNotFound   = errors.New("not found")
	ErrAmbiguous  = errors.New("ambiguous")
)

// Error is the error of a function: its kind, the name of the argument and the rule that the input broke.
type Error struct {
	Kind   error
	Input  string
	Rule   string
	First  string // for ErrAmbiguous: the first key that matches
	Second string // for ErrAmbiguous: the second key that matches
}

func (e *Error) Error() string {
	return fmt.Sprintf("%v: `%s`: %s", e.Kind, e.Input, e.Rule)
}

// Unwrap gives the kind, so that errors.Is(err, ErrNotFound) works.
func (e *Error) Unwrap() error { return e.Kind }

// MeasuredNumber is a value and its standard deviation. An exact number has a deviation of 0.
type MeasuredNumber struct {
	Value  float64
	StdDev float64
}

// Value is the recommended value of a constant, in the unit of Unit.
func Value(c Constant) (float64, error) {
	if c < 0 || int(c) >= count {
		return 0, badConstant()
	}
	return table[c].value, nil
}

// Uncertainty is the standard uncertainty of a constant. It is 0 for an exact constant.
func Uncertainty(c Constant) (float64, error) {
	if c < 0 || int(c) >= count {
		return 0, badConstant()
	}
	return table[c].uncertainty, nil
}

// RelativeUncertainty is the uncertainty divided by the absolute value; it is 0 for an exact constant.
func RelativeUncertainty(c Constant) (float64, error) {
	if c < 0 || int(c) >= count {
		return 0, badConstant()
	}
	e := table[c]
	if e.value == 0 {
		return 0, nil
	}
	if e.value < 0 {
		return e.uncertainty / -e.value, nil
	}
	return e.uncertainty / e.value, nil
}

// Unit is the unit of a constant in ASCII (J Hz-1). A number with no unit gives 1.
func Unit(c Constant) (string, error) {
	if c < 0 || int(c) >= count {
		return "", badConstant()
	}
	return table[c].unit, nil
}

// IsExact is true when the constant is exact: it has no uncertainty.
func IsExact(c Constant) (bool, error) {
	if c < 0 || int(c) >= count {
		return false, badConstant()
	}
	return table[c].uncertainty == 0, nil
}

// Measured gives the constant with its standard uncertainty.
func Measured(c Constant) (MeasuredNumber, error) {
	if c < 0 || int(c) >= count {
		return MeasuredNumber{}, badConstant()
	}
	return MeasuredNumber{table[c].value, table[c].uncertainty}, nil
}

// Name is the name of a constant in plain words.
func Name(c Constant) (string, error) {
	if c < 0 || int(c) >= count {
		return "", badConstant()
	}
	return table[c].name, nil
}

// Key is the name of a constant in snake case, as in spec/constants.tsv.
func Key(c Constant) (string, error) {
	if c < 0 || int(c) >= count {
		return "", badConstant()
	}
	return table[c].key, nil
}

// Find looks for a constant by key, then symbol, then name, then name alias, without regard to case.
// It gives ErrNotFound, or ErrAmbiguous when a symbol or a name means two constants. The argument is "text".
func Find(text string) (Constant, error) {
	for i := range table {
		if strings.EqualFold(table[i].key, text) {
			return Constant(i), nil
		}
	}
	// Each pass looks at the aliases of one kind, then at the name column.
	for _, kind := range []string{"symbol", "name"} {
		found := -1
		for _, a := range aliases {
			if a.kind != kind || !strings.EqualFold(a.text, text) {
				continue
			}
			for i := range table {
				if table[i].key != a.key {
					continue
				}
				if found >= 0 && found != i {
					return 0, &Error{Kind: ErrAmbiguous, Input: "text", First: table[found].key, Second: table[i].key,
						Rule: fmt.Sprintf("%q is `%s` and `%s`", text, table[found].key, table[i].key)}
				}
				found = i
			}
		}
		if found >= 0 {
			return Constant(found), nil
		}
		if kind == "symbol" {
			for i := range table {
				if strings.EqualFold(table[i].name, text) {
					return Constant(i), nil
				}
			}
		}
	}
	return 0, &Error{Kind: ErrNotFound, Input: "text", Rule: fmt.Sprintf("no constant matches %q", text)}
}

// FromKey looks for a constant by its exact key (case-sensitive). The argument is "key_text".
func FromKey(keyText string) (Constant, error) {
	for i := range table {
		if table[i].key == keyText {
			return Constant(i), nil
		}
	}
	return 0, &Error{Kind: ErrNotFound, Input: "key_text", Rule: fmt.Sprintf("no constant has the key %q", keyText)}
}

// Search writes into out, from index 0, the constants whose key, name or alias contains text (without
// regard to case). It gives the number written and stops when out is full.
func Search(text string, out []Constant) (int, error) {
	needle := strings.ToLower(text)
	n := 0
	for i := range table {
		if n == len(out) {
			break
		}
		hit := strings.Contains(strings.ToLower(table[i].key), needle) ||
			strings.Contains(strings.ToLower(table[i].name), needle)
		for _, a := range aliases {
			if !hit && a.key == table[i].key && strings.Contains(strings.ToLower(a.text), needle) {
				hit = true
			}
		}
		if hit {
			out[n] = Constant(i)
			n++
		}
	}
	return n, nil
}

// List gives all the constants, in the order of the table.
func List() ([]Constant, error) {
	all := make([]Constant, count)
	for i := range all {
		all[i] = Constant(i)
	}
	return all, nil
}

// CodataYear is the year of the adjustment of the main table.
func CodataYear() (int, error) { return 2022, nil }

// Years lists the adjustments in the library.
func Years() ([]int, error) { return []int{2010, 2014, 2022}, nil }

// ValueIn is the value of a constant in the adjustment of a year. The argument is "year" or "c".
func ValueIn(c Constant, year int) (float64, error) {
	v, _, err := yearRow(c, year, "year")
	return v, err
}

// MeasuredIn is the constant with its uncertainty in the adjustment of a year.
func MeasuredIn(c Constant, year int) (MeasuredNumber, error) {
	v, u, err := yearRow(c, year, "year")
	if err != nil {
		return MeasuredNumber{}, err
	}
	return MeasuredNumber{v, u}, nil
}

// IsExactIn is true when the constant is exact in the adjustment of a year.
func IsExactIn(c Constant, year int) (bool, error) {
	_, u, err := yearRow(c, year, "year")
	return u == 0, err
}

// ChangeInSigma is (value in toYear - value in fromYear) / uncertainty in fromYear, a number with no unit.
// It gives ErrOutOfRange (argument "from_year") when the constant is exact in fromYear.
func ChangeInSigma(c Constant, fromYear, toYear int) (float64, error) {
	v0, u0, err := yearRow(c, fromYear, "from_year")
	if err != nil {
		return 0, err
	}
	v1, _, err := yearRow(c, toYear, "to_year")
	if err != nil {
		return 0, err
	}
	if u0 <= 0 {
		return 0, &Error{Kind: ErrOutOfRange, Input: "from_year",
			Rule: "the constant is exact in that year, so it has no uncertainty to divide by"}
	}
	return (v1 - v0) / u0, nil
}
