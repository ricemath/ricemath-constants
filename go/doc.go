// Package constants gives the recommended values of the fundamental physical constants (CODATA),
// each with its standard uncertainty, its unit and a flag that says if it is exact.
//
// The library calculates nothing new: it looks up the CODATA 2022 adjustment, with the 2014 and
// 2010 adjustments for comparison, and it can combine a value with its uncertainty.
//
// Example:
//
//	c, err := constants.SpeedOfLight()
//
// Every function gives a value and an error. A rejected input gives an *Error that carries its
// kind (ErrNotFound, ErrAmbiguous or ErrOutOfRange, found with errors.Is) and the name of the
// argument (found with errors.As).
//
// The functions are listed in the package reference at https://pkg.go.dev/ricemath.com/constants.
package constants
