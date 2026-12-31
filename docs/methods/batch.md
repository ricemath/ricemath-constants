# Batch calls

These wrappers are library definitions. They introduce no numerical formula or
constant. The scalar functions and their existing citations define each result.

## value_batch

For each row, call `value` with the corresponding inputs and write the scalar
result unchanged. All input slices and the output must have equal lengths; check
lengths before writing. On a scalar error write NaN and continue through every
row, then return the first error and its index. No allocation or reordered
arithmetic is used. Inputs are constant identifiers and integer years.

## uncertainty_batch

For each row, call `uncertainty` with the corresponding inputs and write the scalar
result unchanged. All input slices and the output must have equal lengths; check
lengths before writing. On a scalar error write NaN and continue through every
row, then return the first error and its index. No allocation or reordered
arithmetic is used. Inputs are constant identifiers and integer years.

## relative_uncertainty_batch

For each row, call `relative_uncertainty` with the corresponding inputs and write the scalar
result unchanged. All input slices and the output must have equal lengths; check
lengths before writing. On a scalar error write NaN and continue through every
row, then return the first error and its index. No allocation or reordered
arithmetic is used. Inputs are constant identifiers and integer years.

## value_in_batch

For each row, call `value_in` with the corresponding inputs and write the scalar
result unchanged. All input slices and the output must have equal lengths; check
lengths before writing. On a scalar error write NaN and continue through every
row, then return the first error and its index. No allocation or reordered
arithmetic is used. Inputs are constant identifiers and integer years.

## change_in_sigma_batch

For each row, call `change_in_sigma` with the corresponding inputs and write the scalar
result unchanged. All input slices and the output must have equal lengths; check
lengths before writing. On a scalar error write NaN and continue through every
row, then return the first error and its index. No allocation or reordered
arithmetic is used. Inputs are constant identifiers and integer years.

