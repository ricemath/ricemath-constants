package constants_test

import (
	"fmt"

	constants "ricemath.com/constants"
)

// ExampleSpeedOfLightF32 is the program of the section "Number types" on README.md.
func ExampleSpeedOfLightF32() {
	h, _ := constants.PlanckF32()
	fmt.Println("planck as float32:", h)

	m, _ := constants.MeasuredInF32(constants.ConstElectronMass, 2014)
	fmt.Println("electron mass in 2014:", m.Value, "+/-", m.StdDev)
	// Output:
	// planck as float32: 6.6260704e-34
	// electron mass in 2014: 9.1093835e-31 +/- 2.8e-38
}
