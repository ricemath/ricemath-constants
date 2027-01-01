# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)







The C library gives each public function of `ricemath-constants` as `rm_constants_<name>`. The header is
`capi/include/ricemath_constants.h`. It needs C99.

## Build and link

```sh
cargo build --release --offline -p ricemath-constants-capi
cc -std=c99 -Icapi/include example.c target/release/libricemath_constants_capi.a -lpthread -ldl -lm -o example
```

Cargo makes a static library (`libricemath_constants_capi.a`), a shared library
(`libricemath_constants_capi.so`, `.dylib` or `.dll`) and a Rust library. The static link needs `-lpthread -ldl -lm`
on Linux. `tools/gen_capi.py` writes the header from the exports.

## Rules for all functions

- A function returns an `int32_t` status. `RM_CONSTANTS_OK` is 0. The other values are
  `RM_CONSTANTS_INVALID_INPUT` (1), `RM_CONSTANTS_LENGTH` (2), `RM_CONSTANTS_OVERFLOW` (3),
  `RM_CONSTANTS_NULL_POINTER` (4) and `RM_CONSTANTS_INTERNAL` (5).
- The last argument is `rm_constants_detail *detail`. It can be `NULL`. On an error it gets `kind` (the status),
  `argument` (the name of the argument, as in the header) and `reason`. Both texts end with a 0 and are cut to fit.
  A successful call does not write it.
- On an error the outputs are unchanged. The one exception is `needed` and `count` (see below), which give the size the
  caller must provide.
- A pointer that must be set and is `NULL` gives `RM_CONSTANTS_NULL_POINTER`; `argument` names it. A pointer for an
  array can be `NULL` when its length is 0.
- The library has no thread-local state, does not allocate and lets no panic out of the boundary. All functions can be
  called from many threads at the same time.
- A constant is a `uint32_t` index in the order of the table. `rm_constants_list` gives the indexes, and
  `rm_constants_from_key` or `rm_constants_find` gives the index of a name. An index that is not below the
  count gives `RM_CONSTANTS_INVALID_INPUT` with `argument` `c`.
- A slice is a pointer and a length. Text input is a pointer and a length in bytes; it has no final 0 and must be UTF-8.
- Text output goes to the caller buffer `buf` of `buf_len` bytes and gets a final 0. `*needed` gets the size with the
  final 0. When `buf_len` is smaller, the status is `RM_CONSTANTS_LENGTH`, `buf` is unchanged and `*needed` is set.
- The Rust crate has no function with a 128-bit integer and no generic function, so the API has no 128-bit struct and no
  choice of integer type. A count is `size_t`, an index `uint32_t`, a year `uint16_t` and a flag `int32_t` (1 or 0).
- `RM_CONSTANTS_OVERFLOW` is for a count that does not fit the C type. No function gives it today.

## Functions

The units are those of `rm_constants_unit` (SI, for example `m s-1`). An exact constant has uncertainty 0.

| Function | Inputs | Result |
|---|---|---|
| `rm_constants_value(c, out)` | constant index | value of the constant (`double`, in its unit) |
| `rm_constants_uncertainty(c, out)` | constant index | standard uncertainty, in the unit |
| `rm_constants_relative_uncertainty(c, out)` | constant index | `uncertainty / abs(value)`, no unit |
| `rm_constants_is_exact(c, out)` | constant index | `*out` is 1 for an exact constant, else 0 |
| `rm_constants_measured(c, value, std_dev)` | constant index | value and standard uncertainty |
| `rm_constants_unit(c, buf, buf_len, needed)` | constant index | unit text (`1` for no unit) |
| `rm_constants_name(c, buf, buf_len, needed)` | constant index | name in plain words |
| `rm_constants_key(c, buf, buf_len, needed)` | constant index | key in snake case |
| `rm_constants_find(text, text_len, out)` | key, symbol or name, ignoring case | index; not found or ambiguous: invalid input, argument `text` |
| `rm_constants_from_key(text, text_len, out)` | exact key | index |
| `rm_constants_search(text, text_len, out, out_len, count)` | text to search | `*count` indexes written, at most `out_len` |
| `rm_constants_list(out, out_len, count)` | array | all indexes; `*count` is the number (226); too small: length |
| `rm_constants_codata_year(out)` | none | `uint16_t` year of the main table (2022) |
| `rm_constants_years(out, out_len, count)` | array | the years 2010, 2014, 2022; too small: length |
| `rm_constants_value_in(c, year, out)` | constant index, year | value in that adjustment; a bad year names `year`, a constant that the year lacks names `c` |
| `rm_constants_measured_in(c, year, value, std_dev)` | as above | value and standard uncertainty in that adjustment |
| `rm_constants_is_exact_in(c, year, out)` | as above | 1 or 0 |
| `rm_constants_change_in_sigma(c, from_year, to_year, out)` | constant index, two years | change in units of the earlier uncertainty, no unit; an exact constant in `from_year` names `from_year` |
| `rm_constants_<name>(out)` | none | value of a named constant |
| `rm_constants_<name>_u(value, std_dev)` | none | value and standard uncertainty of a named constant |

The 20 names are `speed_of_light`, `planck`, `reduced_planck`, `elementary_charge`, `boltzmann`, `avogadro`,
`gas_constant`, `gravitation`, `electron_mass`, `proton_mass`, `neutron_mass`, `atomic_mass_constant`,
`fine_structure`, `vacuum_permittivity`, `vacuum_permeability`, `stefan_boltzmann`, `rydberg`, `bohr_radius`,
`bohr_magneton` and `faraday`. The adjustment of 2018 is not in the library.

## Example

<!-- example:start -->
```c
#include <stdio.h>
#include <string.h>

#include "ricemath_constants.h"

int main(void) {
    rm_constants_detail d;
    uint32_t planck = 0;
    double value = 0.0, sigma = 0.0, change = 0.0;
    char unit[32];
    size_t needed = 0;
    const char *key = "planck";

    if (rm_constants_from_key(key, strlen(key), &planck, &d) != RM_CONSTANTS_OK) return 1;
    if (rm_constants_unit(planck, unit, sizeof unit, &needed, &d) != RM_CONSTANTS_OK) return 1;
    if (rm_constants_measured_in(planck, 2014, &value, &sigma, &d) != RM_CONSTANTS_OK) return 1;
    printf("planck 2014: %.9g +/- %.2g %s\n", value, sigma, unit);
    if (rm_constants_value(planck, &value, &d) != RM_CONSTANTS_OK) return 1;
    printf("planck 2022: %.9g (exact)\n", value);
    if (rm_constants_change_in_sigma(planck, 2014, 2022, &change, &d) != RM_CONSTANTS_OK) return 1;
    printf("change: %.2f sigma\n", change);

    /* An error: the detail names the argument and the reason. */
    if (rm_constants_value_in(planck, 2018, &value, &d) != RM_CONSTANTS_OK) {
        printf("error %d: %s: %s\n", (int)d.kind, d.argument, d.reason);
    }
    return 0;
}
```
<!-- example:output -->
```text
planck 2014: 6.62607004e-34 +/- 8.1e-42 J Hz-1
planck 2022: 6.62607015e-34 (exact)
change: 1.36 sigma
error 1: year: the library has no adjustment of this year, see `years()`
```

## Use a release archive

A version tag (`v*` or `c-v*`) makes the workflow `.github/workflows/c-release.yml` build one archive for each of six
targets and four more for the x86-64 levels: `ricemath-constants-capi-<version>-<target>.tar.gz` (Linux and macOS) or `.zip` (Windows). A start by hand
builds the archives but publishes nothing. Download an archive and `SHA256SUMS.txt` from the release, then check them
with `sha256sum -c SHA256SUMS.txt`.

Each archive has `include/ricemath_constants.h`, `lib/` (the shared and static library; on Windows also the import
library `ricemath_constants_capi.dll.lib`) and the licence files. Unpack it and link:

```sh
tar -xzf ricemath-constants-capi-<version>-x86_64-unknown-linux-gnu.tar.gz
cc -std=c99 -I ricemath-constants-capi-<version>-<target>/include example.c \
   ricemath-constants-capi-<version>-<target>/lib/libricemath_constants_capi.a -lm -ldl -lpthread -o example
```

For the shared library, use `-L .../lib -lricemath_constants_capi`. The program finds the library through the
name it was built with (its SONAME on Linux, its install name `@rpath/...` on macOS): add an rpath with
`-Wl,-rpath,.../lib`, or install the library in a standard folder. Otherwise set `LD_LIBRARY_PATH`
(`DYLD_LIBRARY_PATH` on macOS, `PATH` on Windows).

### Which archive to take

Take the normal archive (first row): it runs on every processor of its target and is the recommended one. The level
archives are built for newer x86-64 processors with `-C target-cpu=<level> -C target-feature=-fma` (never `native`; no
fused multiply-add, so no result bit changes). Before packing, the workflow replays the fixtures on the library; the
bits equal the baseline. A build machine without v4 builds the v4 archive and does not run it; the release text says so.

| Archive ending | Processor | Use |
| --- | --- | --- |
| `<target>` (six targets, Windows on ARM included) | any of the target | normal, recommended |
| `x86_64-unknown-linux-gnu-x86-64-v3`, `x86_64-pc-windows-msvc-x86-64-v3` | AVX2, BMI2 | optional |
| `x86_64-unknown-linux-gnu-x86-64-v4`, `x86_64-pc-windows-msvc-x86-64-v4` | AVX-512 (F, BW, CD, DQ, VL) | optional |

To see the level of a processor: on Linux, `grep -ow 'avx2\|avx512f' /proc/cpuinfo | sort -u` (avx2 means v3 or
better, avx512f means v4 candidate); on Windows, `IsProcessorFeaturePresent` 40 (AVX2) and 41 (AVX-512F), or the
processor name in System Information.

## Release notes

### 0.1.0

- First release of the C library: one `rm_constants_` function for each public function of the Rust crate, and the header `ricemath_constants.h`.

## Technical notes

`tools/gate.sh` fails when the header is not current.

`tools/gate.sh` builds the example program, runs it and compares its output with the block in the Example section.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
