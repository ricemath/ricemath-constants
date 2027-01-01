Status: draft for the owner. Not posted.

# Before a post, the owner checks

- The repository is public.
- The tag or commit of the install line exists (`TAG-OR-COMMIT` in the install line below; `git tag -l` showed no tag in this run).
- The rules of the venue were read again on the day of the post.
- The Blood version of the text is still the tested one (0.0.25, from `blood/README.md`).

# Result of this run

Nothing was posted, sent or submitted. No account was made, and no login was made anywhere. No issue, discussion or pull request was opened. No message was sent to a person. The web was not read in this run, so every venue below is marked `not read in this run`.

# Venues

The venues come from the repository and from `blood guide packages` (run in this run). The Blood project pages (https://github.com/anomalyco/blood) were not read in this run, so no venue of the Blood project is named as a fact here.

## Blood project pages (README, contribution rules, discussions, package list, chat or forum)

- Name: not read in this run
- Link: https://github.com/anomalyco/blood (not read in this run)
- What it is: not read in this run
- Who may post: not read in this run
- Posting rules: not read in this run
- Account needed: not read in this run
- Form (length, title, tags): not read in this run
- Date read: not read in this run

## General programming-language news

Not named by any page read in this run. Not read in this run.

## Where to report a fault

- Name: the issue page of the repository of this package
- Link: https://github.com/ricemath/ricemath-constants/issues (derived from the repository address in `blood/README.md`; the page was not read in this run)
- What it is: the issue page of the repository
- Who may post: not read in this run
- Posting rules: not read in this run
- Account needed: not read in this run
- Form: not read in this run
- Date read: not read in this run

# Texts

## Short text (at most 280 characters)

Ricemath-constants for Blood: CODATA 2022 physical constants with standard uncertainties. Native Blood package, no C code. Each ported function gives the same bits as the Rust library in the tests. Blood is pre-alpha; this package is young. MIT OR Apache-2.0.

## One paragraph

ricemath_constants is a Blood package that gives the recommended values of the fundamental physical constants (CODATA 2022, with the adjustments of 2014 and 2010), each with its standard uncertainty and its SI unit. It is written in Blood only, with no C library and no Rust library, and it declares no capability (`caps: []`). Each ported function gives the same bits as the Rust library in the tests of the repository. The port covers the functions listed in the table of `blood/README.md`; the functions named in its `Not in this language:` line are not ported. The package is tested with Blood 0.0.25 only. Blood is pre-alpha and not for production use, and this package is young. It is licensed under MIT OR Apache-2.0. To add it, run `blood pkg add https://github.com/ricemath/ricemath-constants.git --rev FULL_COMMIT_HASH --path blood/constants` and then `blood pkg lock`, with the 40-digit commit of the version that you want in place of `FULL_COMMIT_HASH` (the commit is `TAG-OR-COMMIT` until the owner names it). Report a fault at https://github.com/ricemath/ricemath-constants/issues.

## Long text

Title: ricemath_constants: CODATA physical constants for Blood

ricemath_constants is a package for Blood, written in Blood only. It gives the recommended values of the fundamental physical constants, taken from the CODATA 2022 adjustment, with the adjustments of 2014 and 2010 as well. Each constant has its standard uncertainty and its SI unit. An exact constant has an uncertainty of zero. You can find a constant by its key, its symbol or its name, and you can read its value, its uncertainty or both as a measured value.

The package is a native Blood package. It has no C code and it does not use the Rust library. It declares no capability: its manifest says `caps: []`. Each ported function gives the same bits as the Rust library in the tests of the repository. Not every function is ported. The functions named in the line `Not in this language:` of the package page are left out, because they need shared number types that are not yet a Blood package.

The package is tested with Blood 0.0.25 only. Blood is pre-alpha. It changes often and it is not for production use. This package is young, and its interface may change.

The package is licensed under the MIT licence or the Apache Licence 2.0, at your option. To add it to your own Blood package, run the install line from the package page, then run `blood pkg lock`. To report a fault, open an issue in the repository at https://github.com/ricemath/ricemath-constants/issues.

# Proof of each statement

- Native Blood package, no C code, `caps: []`: `blood/constants/package.blood`; `blood/README.md` section "What it does".
- Same bits as the Rust library in the tests: `blood/check/main_tests.blood`, `blood/check/replay.py`, `blood/check/named.blood`; `tools/blood_gate.py` (named replay, lines 159 to 175).
- Functions ported and not ported: the table and the line `Not in this language:` in `blood/README.md`; the check of the named group in `tools/blood_gate.py` (lines 159 to 170).
- Blood 0.0.25 tested: `blood/README.md` ("tested with Blood 0.0.25 only"); the compiler reports `blood 0.0.25 (store vintage #e480e909)`.
- Pre-alpha, not for production, young package: `blood/README.md` (paragraph after the title).
- Licence MIT OR Apache-2.0: `blood/README.md` (last section); `AGENTS.md` (licence line).
- CODATA 2022 and the adjustments of 2014 and 2010: `blood/constants/table_2022.blood`, `blood/constants/table_2014.blood`, `blood/constants/table_2010.blood`; `blood/README.md` "What it does".
- Install line: `blood/README.md` section "Install" (the same line, with `FULL_COMMIT_HASH` kept as written there).
- Fault report address: derived from the repository address in `blood/README.md`; no issue page is named in the repository (`grep` for "issues" found none in `README.md`, `blood/README.md`).
- Tag or commit: `git tag -l` shows no tag; the install line uses `TAG-OR-COMMIT`.
