package constants_test

import (
	"errors"
	"fmt"

	constants "github.com/ricemath/ricemath-constants/go"
)

// Example is the program on README.md; its output is the output shown there.
func Example() {
	c, _ := constants.SpeedOfLight()
	fmt.Println("speed of light:", c)

	m, _ := constants.Measured(constants.ConstElectronMass)
	unit, _ := constants.Unit(constants.ConstElectronMass)
	fmt.Println("electron mass:", m.Value, "+/-", m.StdDev, unit)

	_, err := constants.Find("no such constant")
	var e *constants.Error
	if errors.As(err, &e) {
		fmt.Println("not found:", errors.Is(err, constants.ErrNotFound), "argument:", e.Input)
	}
	fmt.Println(err)
	// Output:
}
