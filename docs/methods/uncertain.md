# Methods: Measured

`Measured<f64>` holds a value and a standard deviation. The rules are in `spec/uncertainty.md`; they are defined by this library.

## Measured::new

What it calculates: a measured number from a value and a standard deviation. Steps: when `std_dev` is finite and `>= 0` it stores both; otherwise it returns an error. The value is not checked; the function that receives it checks the range. Valid range: any value; `std_dev` finite and not negative. Errors: `UncertainError::BadStdDev` for a negative, infinite or NaN standard deviation. Derivation: a definition; no equation.

## Measured::exact

What it calculates: an exact number. Steps: a `const` function that stores the value and a standard deviation of 0. Valid range: any value. Errors: none.

## Measured::value and Measured::std_dev

What they calculate: the stored value, and the stored standard deviation. Steps: each is a `const` function that returns a field. Valid range: none. Errors: none.
