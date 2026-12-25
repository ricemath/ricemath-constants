# ricemath-constants for Go

Pure Go (standard library only, no cgo). Module `github.com/ricemath/ricemath-constants/go`, package `constants`.

```go
c, _ := constants.SpeedOfLight()          // 299792458
m, _ := constants.Measured(constants.ConstElectronMass)
_, err := constants.Find("no such constant")
errors.Is(err, constants.ErrNotFound)     // true
var e *constants.Error
errors.As(err, &e)                        // e.Input == "text"
```

Each function gives a value and an error. `tools/gen_go.py` writes `table.go` and `named.go`.

## Functions with no Go twin

Every public function of the Rust crate has a Go function. A Rust function with no twin is listed here as ``- `Name`: reason``; the test `TestCoverageComplete` reads this page. None is listed now.
