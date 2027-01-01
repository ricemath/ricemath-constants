"""Write the generated files of perl/ from spec/constants.tsv and tests/data/named_constants.tsv.

  gen_perl.py              write the files into perl/
  gen_perl.py --check      fail when a committed file differs from the output
  gen_perl.py --out DIR    write the files into DIR (it must exist)

Files: perl/lib/Math/RiceMath/Constants/Named.pm (the named functions with their POD) and perl/README.md.
"""
import csv
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = {"Named.pm": "perl/lib/Math/RiceMath/Constants/Named.pm", "README.md": "perl/README.md"}


def tsv(path):
    with open(ROOT / path, newline="", encoding="utf-8") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def named():
    rows = {r["key"]: r for r in tsv("spec/constants.tsv")}
    out = []
    for r in tsv("tests/data/named_constants.tsv"):
        row = rows[r["key"]]
        out.append((r["function"], row["name"], row["unit"]))
    if len(out) < 20:
        raise SystemExit("gen_perl: fewer than 20 named functions")
    return out


def named_pm(items):
    out = ["# Written by tools/gen_perl.py from spec/constants.tsv. Do not edit by hand.",
           "package Math::RiceMath::Constants::Named;", "use strict;", "use warnings;", "",
           "our $VERSION = '0.1.0';", "", "our @FUNCTIONS = qw(" + "\n    " + "\n    ".join(f for f, _, _ in items) + "\n);", "",
           "1;", "", "__END__", "", "=head1 NAME", "",
           "Math::RiceMath::Constants::Named - the named functions of Math::RiceMath::Constants", "",
           "=head1 DESCRIPTION", "",
           "Each function below is in L<Math::RiceMath::Constants>. It takes no argument.",
           "The plain form gives the value. The form with C<_u> gives a hash reference with the keys",
           "C<value> and C<std_dev>. A constant with no unit has the unit C<1>.", "",
           "=head1 FUNCTIONS", ""]
    for f, name, unit in items:
        out += [f"=head2 {f}", "", f"    my $v = {f}();", "",
                f"The value of the {name}, in {unit}.", "",
                f"=head2 {f}_u", "", f"    my $m = {f}_u();", "",
                f"The value and standard uncertainty of the {name}, both in {unit}. The result is C<{{ value =E<gt> ..., std_dev =E<gt> ... }}>.", ""]
    out += ["=cut", ""]
    return "\n".join(out)


GENERAL = [
    ("value($c)", "number", "The value of the constant, in its unit (see `unit`)."),
    ("uncertainty($c)", "number", "The standard uncertainty, in its unit. It is 0 for an exact constant."),
    ("relative_uncertainty($c)", "number", "The standard uncertainty divided by the value. It has no unit."),
    ("unit($c)", "text", "The unit as text, for example `m s-1`. A number with no unit gives `1`."),
    ("is_exact($c)", "1 or 0", "1 when the constant is exact (no uncertainty), else 0."),
    ("measured($c)", "hash reference", "The value and the standard uncertainty, as `{ value => ..., std_dev => ... }`, in the unit of the constant."),
    ("name($c)", "text", "The name of the constant in plain words."),
    ("key($c)", "text", "The key of the constant in snake case."),
    ("find($text)", "index", "The index of the constant that matches the text (key, symbol or name)."),
    ("from_key($text)", "index", "The index of the constant with this exact key (case-sensitive)."),
    ("search($text)", "array reference", "The indexes of the constants that match the text. An empty text matches all."),
    ("list()", "array reference", "The indexes of all constants, in the order of the table."),
    ("codata_year()", "year", "The year of the CODATA adjustment of the main table."),
    ("years()", "array reference", "The years of the adjustments that the library has, from the oldest."),
    ("value_in($c, $year)", "number", "The value of the constant in the adjustment of that year, in its unit."),
    ("measured_in($c, $year)", "hash reference", "The value and standard uncertainty in the adjustment of that year."),
    ("is_exact_in($c, $year)", "1 or 0", "1 when the constant is exact in the adjustment of that year, else 0."),
    ("change_in_sigma($c, $from_year, $to_year)", "number", "The change of the constant between two adjustments, in units of the earlier standard uncertainty. It has no unit."),
]

HEAD = """# Math::RiceMath::Constants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)

The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. Perl 5.20 or later.
Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index, its key (`'planck'`) or a search. A function returns a number,
a text, a list in an array reference, or a hash reference with the keys `value` and `std_dev`.
The values of the CODATA 2022 table are the main ones. The adjustments of 2014 and 2010 are there too
(`value_in`, `measured_in`, `is_exact_in`, `change_in_sigma`).

## Install

There is no CPAN release yet. After the first release, install with
`cpanm Math::RiceMath::Constants`. Until then, use the source checkout instructions below.

The module needs the C library `ricemath_constants_capi` and FFI::Platypus. Get a C library
archive from [the releases](https://github.com/ricemath/ricemath-constants/releases), or build
it from this repository with `cargo build --locked --release -p ricemath-constants-capi`.
Set `RICEMATH_CONSTANTS_LIB` to the full path of the library file:
`libricemath_constants_capi.so` on Linux, `libricemath_constants_capi.dylib` on macOS,
or `ricemath_constants_capi.dll` on Windows.

Without that variable, the module tries the optional `Alien::RiceMath` module, then the system
library folders through FFI::CheckLib, then this repository's `target/release` and `target/debug`.
Alien::RiceMath is never required to install the Perl module. To install from a source checkout:

```
cpanm --installdeps ./perl
cd perl && perl Makefile.PL && make && make test && make install
```

## Example

```perl
use Math::RiceMath::Constants qw(speed_of_light measured unit);

print speed_of_light(), "\\n";
my $m = measured('electron_mass');
print "$m->{value} $m->{std_dev} ", unit('electron_mass'), "\\n";
```

Output:

```
299792458
9.1093837139e-31 2.8e-40 kg
```

## Errors

A function that rejects an input dies with an object of the class `Math::RiceMath::Constants::Error`.
The object has three methods: `kind` (`invalid_input`, `length`, `overflow`, `null_pointer` or `internal`),
`name` (the argument that is wrong) and `reason` (the rule that failed). Print the object to get the text.

```perl
use Math::RiceMath::Constants qw(value_in);

eval { value_in('planck', 2018) };
print join(' | ', $@->kind, $@->name, $@->reason), "\\n" if ref $@;
```

Output:

```
invalid_input | year | the library has no adjustment of this year, see `years()`
```

## Functions

A constant `$c` is an index (a whole number) or a text (key, symbol or name). Import a function by its name,
or import all with `use Math::RiceMath::Constants qw(:all)`. Each function has POD.

| Call | Result | What it does |
|---|---|---|
"""

TAIL = """
## Batch calls

The Perl interface returns scalar values. For table rows, fill a Perl array
with a loop over the corresponding scalar call:

- `value_batch`: Use a Perl loop over `value` to fill the output array.
- `uncertainty_batch`: Use a Perl loop over `uncertainty` to fill the output array.
- `relative_uncertainty_batch`: Use a Perl loop over `relative_uncertainty` to fill the output array.
- `value_in_batch`: Use a Perl loop over `value_in` with each row's adjustment year.
- `change_in_sigma_batch`: Use a Perl loop over `change_in_sigma` with each row's two adjustment years.

These batch calls write into caller-owned double buffers in C and Python;
this Perl interface uses Perl arrays and scalar results instead.

Each named function has a form with `_u` that returns the hash reference. The number has the unit in the table.
A constant with no unit has the unit `1`.

## Release notes

- 0.1.0: first version. The 18 general functions, 20 named functions with their `_u` forms, and the error class.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
"""


def readme(items):
    out = [HEAD.rstrip("\n")]
    for call, result, what in GENERAL:
        out.append(f"| `{call}` | {result} | {what} |")
    for f, name, unit in items:
        out.append(f"| `{f}()` | number | The value of the {name}, in {unit}. |")
        out.append(f"| `{f}_u()` | hash reference | The value and standard uncertainty of the {name}, both in {unit}. |")
    return "\n".join(out) + "\n" + TAIL


def build():
    items = named()
    return {"Named.pm": named_pm(items), "README.md": readme(items)}


def main():
    args = sys.argv[1:]
    files = build()
    if "--check" in args:
        bad = [p for k, p in FILES.items() if not (ROOT / p).is_file() or (ROOT / p).read_text(encoding="utf-8") != files[k]]
        if bad:
            raise SystemExit("gen_perl: out of date: " + ", ".join(bad))
        print("gen_perl: files are current")
        return
    if "--out" in args:
        base = Path(args[args.index("--out") + 1])
        for k, text in files.items():
            (base / k).write_text(text, encoding="utf-8")
        return
    for k, text in files.items():
        (ROOT / FILES[k]).write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
