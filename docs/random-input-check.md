# Random input check

`tools/random_check.py` uses Python's standard library and `ctypes` to call the C library.
Each gate run draws a fresh seed with `secrets.randbits(63)` and checks 200 valid cases
per eligible C export. The first line prints `random check: seed N`. This is a comparison
of number forms with their plain C functions, not an independent mathematical oracle.
The generated table also contains plain calls for later language and oracle checks.

Build and run from the repository root:

```sh
python3 -I tools/parts.py --write
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants-capi
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table /tmp/random.tsv
```

Use `--count N` to change the case count and `--library FILE` to select another build of
the same C library. A missing Python interpreter, checker, library, or empty table fails
the gate step `tools/gate.d/40-random-inputs.sh`; the step skips nothing. The gate writes
its table to `$WORK/random.tsv`, using a temporary work directory for this step.

To repeat a failure, set `RICEMATH_RANDOM_SEED` to the integer printed by that run:

```sh
RICEMATH_RANDOM_SEED=123 python3 -I tools/random_check.py --table /tmp/repeat.tsv
```

Replace `123` with the reported seed. With the same source, library, count, and input
lists, a seed gives identical output and table bytes. Normal runs do not set this variable.
The final failure line includes the exact repeat command variable. Each failed case
prints the function, seed, inputs in 17-digit decimal and hexadecimal bits, actual and
expected results, difference, and limit. The process exits 1. Keep the seed with a finding;
a failed random case needs investigation.

## Eligible functions and input sources

The checker reads every status-returning export in `capi/include/ricemath_constants.h`.
Inputs and results may be floating-point or integer scalars or recognized number-form
structures. The current header represents uncertain outputs as two pointers (`value`
and `std_dev`); these are written as one uncertain table cell. Arrays, text, and other
structures require a reason in `tools/random_inputs.d/not-drawn.tsv`. Missing or stale
omissions fail the check. Functions without an input source are printed by name in the
`no inputs: N` line. Zero-argument numeric getters need no input example.

Input selection uses `tools/random_inputs.d/ranges.tsv` first, then the example in
`docs/number-forms.tsv` (or its module lists), then the example in `spec/functions/NAME.yaml`.
Numeric examples are parsed as data, never evaluated as code. Real example inputs get a
factor uniform in the logarithm from 1/4 through 4; integer examples stay unchanged.
A range row contains `function`, `input`, `low`, `high`, `kind` (`real`, `log`, or `integer`),
`reason`, `check`, and optional comma-separated integer `choices`. The discrete choices
express non-contiguous valid identifiers and adjustment years. Domains shared by forms
use the plain name; an individual form can override that row. Ranges do not change limits.

`tools/oracle/random_ranges.py` generates the current selector rows from the checked
constant tables and adjustment table filenames. Current lookups draw across all current
constant indices. Year lookups use constants present in every adjustment, and
`change_in_sigma` uses constants with nonzero uncertainty in every adjustment. This keeps
the initial domains valid while varying both identifiers and years. Regenerate with
`python3 -I tools/oracle/random_ranges.py`; `--check` verifies the generated list.

After an error status the checker redraws up to 20 times for that case. Exhausting the
redraws fails the run and reports the last inputs and status. A run with no valid case
also fails. Inputs accepted by a form must also be accepted by its plain function.

## Form comparisons and limits

The tool names its limits near the top of `tools/random_check.py`:

| Form | Check |
| --- | --- |
| `f32`, rounded or no list entry | Plain call at the single-precision input values, rounded once to single precision; compare bits. Both fields of a measured result are compared. |
| `f32`, native | Relative error at most `NATIVE_REL_LIMIT = 1e-4`. |
| `u` | Nominal value has the same double bits as the plain result; standard uncertainty is finite and nonnegative. |
| `ratio` or `i64`, rounded | Same double bits as the plain result at each exact input converted to a double. |
| `ratio` or `i64`, exact | Relative error at most `EXACT_REL_LIMIT = 1e-9` or absolute error at most `EXACT_ABS_LIMIT = 1e-12`. |

Ratio structures use small numerators with absolute value at most `SMALL_INTEGER_MAX = 1000`
and denominators from 1 through 1000. Measured inputs use nonnegative standard uncertainty
from the absolute nominal value times `UNCERTAINTY_LOW = 1e-6` through
`UNCERTAINTY_HIGH = 1e-2`. This header currently exports neither ratio inputs nor integer
number forms; the scalar integer arguments are constant indices and adjustment years.
Named constants have no inputs, so repeated cases call the same getter.

Do not increase a tolerance or trim a domain to hide a discovered fault. Small C-layer
or generated-form fixes need a stored regression case produced by an oracle generator.
Other real faults belong in `tools/random_inputs.d/findings.tsv`: `function`, `seed`,
`inputs`, `actual`, `expected`. An entry excludes that function (and its forms when it names
the plain function). Every run prints `open findings: N`. The initial findings list is empty.
A documented exception to a form rule needs its own range row with a reason and the
replacement check implemented specifically for that function; none is currently needed.

## Table format

`--table FILE` writes ASCII with LF newlines. The first line is `# seed N`. Each following
line contains the C function name without `rm_constants_`, one cell per input in prototype
order, and the result cell, separated by tabs. Zero-argument calls have only a name and
result. Plain functions and forms are separate rows. A successful run ends with
`random check: N cases, M functions, 0 failures`.

| Cell | Encoding |
| --- | --- |
| Double | `d:` followed by 16 hexadecimal digits, most significant byte first |
| Single | `f:` followed by 8 hexadecimal digits, most significant byte first |
| Integer | `i:` followed by a decimal integer |
| Ratio | `r:` followed by signed numerator, `/`, and positive denominator |
| Uncertain | `u:` followed by two complete `d:` cells separated by a comma: value, standard uncertainty |

`tests/random_inputs.rs` checks CLI replay, fresh inputs, failure status and diagnostics,
header coverage, generated domains, and gate dependency failures. `--self-test` uses an
identity stand-in, including a deliberately wrong float form and bounded rejection cases.
The tests take less than one minute and use no Python test framework.

## Independent references

`python3 -I tools/random_check.py --reference` draws new inputs as in the other modes and calls
the C library. It then calculates the result again with mpmath 1.3.0 at 50 digits and compares
within the limit of the stored-table test in `tests/`. The references are in
`tools/random_reference.d/PROGRAM.tsv`, one file for each program of `tools/oracle/`, with the columns
`function`, `program`, `callable`, `args`, `rel`, `abs`, `source`. The tool imports the program as a
module (each program writes its table only under `if __name__ == "__main__":`). In `args`, an input
name passes that input, `key:NAME` passes the row key of the constant index, and `@function`
passes the function name. `abs` is a number or the name of a callable of the program that gives the
absolute limit for the same arguments. A line with `none` in `program` gives the reason in `source`.
A callable that returns `None` has no value for that case; the run prints how many such cases there were.

A missing mpmath prints `MISSING TOOL: mpmath (version 1.3.0)` and exits 1. Each run prints
`reference: A functions, none: B, no line: C, open findings: D`. The gate runs `--reference --complete`,
which fails for a drawn function with no line. A failed case prints the seed, function, inputs,
Rust result, reference result, difference and limit. `--self-test` proves that a wrong reference
exits 1. Counts at the last change: reference 28, none 2 (`relative_uncertainty`, `codata_year`),
no line 0, open findings 0. Forms (`_f32`, `_u`) are checked against their plain function and
so take the line of the plain function. A real fault goes into `tools/random_inputs.d/findings.tsv`
after the reference is proved right; limits are never made larger.
