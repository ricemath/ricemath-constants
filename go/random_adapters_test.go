package constants_test

import (
	"fmt"

	c "ricemath.com/constants"
)

// The adapters turn the table inputs (integers) into the call of one Go function, by its shape.
// There is one adapter for each shape, not one for each function.

func need(args []int64, n int) error {
	if len(args) != n {
		return fmt.Errorf("the function takes %d inputs, the table has %d", n, len(args))
	}
	return nil
}

func dbl(v float64, err error) (outcome, error) { return outcome{kind: 'd', v: [2]float64{v}}, err }
func sgl(v float32, err error) (outcome, error) {
	return outcome{kind: 'f', v: [2]float64{float64(v)}}, err
}
func mes(m c.MeasuredNumber, err error) (outcome, error) {
	return outcome{kind: 'u', v: [2]float64{m.Value, m.StdDev}}, err
}
func mesF(m c.MeasuredNumberF32, err error) (outcome, error) {
	return outcome{kind: 'U', v: [2]float64{float64(m.Value), float64(m.StdDev)}}, err
}
func flag(b bool, err error) (outcome, error) {
	n := int64(0)
	if b {
		n = 1
	}
	return outcome{kind: 'i', i: n}, err
}

func noArg(f func() (float64, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 0); err != nil {
			return outcome{}, err
		}
		return dbl(f())
	}
}

func noArgU(f func() (c.MeasuredNumber, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 0); err != nil {
			return outcome{}, err
		}
		return mes(f())
	}
}

func noArgF(f func() (float32, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 0); err != nil {
			return outcome{}, err
		}
		return sgl(f())
	}
}

func noArgI(f func() (int, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 0); err != nil {
			return outcome{}, err
		}
		n, err := f()
		return outcome{kind: 'i', i: int64(n)}, err
	}
}

func byC(f func(c.Constant) (float64, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 1); err != nil {
			return outcome{}, err
		}
		return dbl(f(c.Constant(a[0])))
	}
}

func byCBool(f func(c.Constant) (bool, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 1); err != nil {
			return outcome{}, err
		}
		return flag(f(c.Constant(a[0])))
	}
}

func byCU(f func(c.Constant) (c.MeasuredNumber, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 1); err != nil {
			return outcome{}, err
		}
		return mes(f(c.Constant(a[0])))
	}
}

func byCY(f func(c.Constant, int) (float64, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 2); err != nil {
			return outcome{}, err
		}
		return dbl(f(c.Constant(a[0]), int(a[1])))
	}
}

func byCYF(f func(c.Constant, int) (float32, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 2); err != nil {
			return outcome{}, err
		}
		return sgl(f(c.Constant(a[0]), int(a[1])))
	}
}

func byCYBool(f func(c.Constant, int) (bool, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 2); err != nil {
			return outcome{}, err
		}
		return flag(f(c.Constant(a[0]), int(a[1])))
	}
}

func byCYU(f func(c.Constant, int) (c.MeasuredNumber, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 2); err != nil {
			return outcome{}, err
		}
		return mes(f(c.Constant(a[0]), int(a[1])))
	}
}

func byCYUF(f func(c.Constant, int) (c.MeasuredNumberF32, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 2); err != nil {
			return outcome{}, err
		}
		return mesF(f(c.Constant(a[0]), int(a[1])))
	}
}

func byCYY(f func(c.Constant, int, int) (float64, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 3); err != nil {
			return outcome{}, err
		}
		return dbl(f(c.Constant(a[0]), int(a[1]), int(a[2])))
	}
}

func byCYYF(f func(c.Constant, int, int) (float32, error)) randomFunc {
	return func(a []int64) (outcome, error) {
		if err := need(a, 3); err != nil {
			return outcome{}, err
		}
		return sgl(f(c.Constant(a[0]), int(a[1]), int(a[2])))
	}
}
