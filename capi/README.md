# C library

See [the C API page](../docs/c-api.md) for installation, errors and the full example.

## Number types

The plain functions use `double`. The `_f32` forms use `float` outputs, calculate
in `double`, and round once. Their indexes and years stay integers. For example:

```c
double wide;
float single;
rm_constants_speed_of_light(&wide, NULL);
rm_constants_speed_of_light_f32(&single, NULL);
printf("%.0f %.0f\n", wide, (double)single);
/* Output: 299792458 299792448 */
```

`measured_in_f32` writes both the value and its standard uncertainty as `float`.
An output above the finite range of `float` returns `RM_CONSTANTS_OVERFLOW`;
all outputs stay unchanged on any error. Small values can round to zero.

There are no `_ratio` or `_i64` forms in the shared number-forms list: none of
these functions takes a real parameter. There is therefore no `rm_ratio` input
or result in this API. A zero denominator and the integer 2^53 + 1 have no ratio
entry point here. In C, converting `int64_t` to `double` can silently lose digits
above 2^53; a future `_i64` form is necessary to check that conversion. An
`int32_t` fits into `int64_t` without loss.

The named getters and `value_in`, `measured_in`, and `change_in_sigma` have the
listed `_f32` forms. `find`, `from_key`, `search`, `list`, `codata_year`, `years`
and `is_exact_in` have no such forms: they return indexes, flags or lists rather
than real numbers. The generic `value`, `uncertainty`, `relative_uncertainty`
and `measured` calls have no forms selected by the shared index. Text and flag
getters keep their existing types. List and buffer functions keep their
caller-owned storage, with no allocation by the library.
