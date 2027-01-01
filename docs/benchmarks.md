# Batch calls and SIMD

Five plain numeric functions are selected for processing rows of constants:
`value`, `uncertainty`, `relative_uncertainty`, `value_in`, and `change_in_sigma`.
Their batch forms take a slice for each input and a caller-owned output slice.
These calls can move a loop over rows into the library through one C or Python
call. Named getters have no input and return the same constant each time; a
caller can obtain that value once. Search, text, flags and measured pairs are
outside this selection of plain numeric results.

| Scalar function | Why batch it | SIMD candidate | Reason |
|---|---|---|---|
| `value` | Read values for a column of constant identifiers. | No | Its work is a table lookup, without arithmetic to vectorize. |
| `uncertainty` | Read uncertainties for a column of identifiers. | No | Its work is a table lookup, without arithmetic to vectorize. |
| `relative_uncertainty` | Compute relative uncertainties for rows of constants. | Yes, arithmetic only | After lookup and the zero-value check, the calculation is absolute value and division. Table access and branching still apply. |
| `value_in` | Read values for rows with different adjustment years. | No | It selects a table and searches for a key in an older adjustment; the main work is lookup. |
| `change_in_sigma` | Compare adjustments for rows of constants. | No | It selects and searches adjustment tables before subtraction and division; the complete call is not a fixed arithmetic sequence. Its final arithmetic alone could be vectorized. |

A SIMD candidate here describes the arithmetic, not a claim that a vectorized
implementation would make the whole call faster. None of these calls uses
exp, log, pow, sin or cos. No SIMD kernel is provided. No timing or speedup was
measured in this run.

## Results and errors

Rust calls are in `ricemath_constants::batch`. For example:

```rust
use ricemath_constants::{batch::value_batch, value, Constant};
let constants = [Constant::Planck, Constant::SpeedOfLight];
let mut out = [0.0; 2];
value_batch(&constants, &mut out).unwrap();
for (&c, &v) in constants.iter().zip(&out) {
    assert_eq!(v.to_bits(), value(c).to_bits());
}
```

Every result is the scalar result with the same bits. Batch calls invoke the
scalar function without reordering arithmetic or introducing fused operations.
Lengths must agree. A length error leaves all output elements unchanged. An
invalid element becomes NaN; later rows are still evaluated. The returned
`BatchError::Element` holds the first failing index and its scalar error.
Inputs are constant identifiers and integer years, so a Rust input cannot
contain NaN or infinity. Output NaN is the marker for an invalid row.

The C calls have the prefix `rm_constants_` and suffix `_batch`. Each input
array has `c_len` elements; `out_len` must equal `c_len`. The `failed` pointer
receives the first invalid row, or `SIZE_MAX` on success. Error detail is that
of the first scalar failure. A zero-length input or output may be NULL. All
other pointers must refer to aligned memory of the declared size, and input,
output, `failed`, and detail memory must be disjoint.

Python exposes the same five names. Constant inputs may contain integer indexes
or names. Year inputs contain integers. The output accepts any writable,
contiguous buffer of native doubles, including `array.array('d')`, a ctypes
double array, or a compatible memoryview. Read-only, noncontiguous and other
formats are rejected before writing. For example:

```python
from array import array
import pyrmathconstants as rm
out = array('d', [0.0, 0.0])
rm.value_batch(['planck', 'speed_of_light'], out)
```

On an element error Python completes the output and raises `ConstantsError`
with an `index` attribute identifying the first failed row. NaN, infinity,
and other noninteger identifiers or years are invalid rows. Length and output
buffer errors leave the buffer unchanged.

## Validation

`tests/batch.rs` compares scalar `to_bits()` results at lengths 0, 1, 63, 64,
65 and 200, checks length errors, and checks isolation and ordering of invalid
rows. `capi/tests/batch.rs` checks the C boundary and `python/tests/test_batch.py`
checks double buffers, invalid elements and scalar bit equality.

JavaScript also provides these five batch calls with camelCase names, such as
`valueBatch(constants, out)`. The output is a caller-owned `Float64Array`; inputs
are arrays of constant references and integer years. The wrapper sends chunks
of up to 16 rows through fixed WebAssembly buffers, preserving scalar bits.
Length errors leave output unchanged. Invalid rows receive NaN, processing
continues, and the first `ConstantsError` has an `index` property.
