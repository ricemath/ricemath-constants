# Repository rules

Read README.md and PLAN.md first. CLAUDE.md points here.
Keep the crate `no_std`; no unsafe code. The folder capi/ uses `unsafe` only at the C boundary, each time with a `// SAFETY:` comment. The folder wasm/ has no `unsafe` block; only the `no_mangle` export attributes need the lint allowed. Licence: MIT OR Apache-2.0.
Copyright (c) 2026 Kevin J. Rice. Do not change the licence text.
Read only sources recorded in PROVENANCE.md; record each new source before using it.
Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
A new public function comes with its entry in docs/bibliography/functions.toml and its method section in docs/methods/; tools/bibliography.py --check must pass.
Do not read, download, run or copy Numerical Recipes, GSL or other GPL/LGPL code.
Write Rust code from the mathematics; never port upstream code.
Never type fixture values: generate them with tools/oracle/ generators.
A citation has a source, locator and read value (direct, via or none).
Write `missing` for any locator that was not read.
A row names its files and starts with a failing Rust test; keep changes scoped.
New files belong in folders. Use Rust tests; this crate has no pytest tests.
Generated reports go in docs/ (for example docs/validation-report.json), never the root.
Code and comments contain no private paths, hosts, secrets or development branches.
Do not publish or push. Keep tools/gate.sh green; its final line is GATE GREEN.
Run builds with nice -n 10 and cargo -j 2, --offline and --locked.
Run no other project's tests. Pin every CI action by its full commit hash.

## Lint

The crate has lint standard v1 (tools/lint/). New code in src/ has no `[i]` index, no unwrap, no panic and no `#[allow]`. An exception is an `expect` with a reason, and its line is in tools/lint/baseline.txt (`python3 tools/lint/check_lints.py --write`). A new Python file has no ruff finding.

## Rules of this library

These rules go before the rules above when the two differ.

Read spec/uncertainty.md and spec/exact.md before the first change. Do not change these two files.
`f64` only. All transcendental mathematics goes through `libm`. No other dependency. Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
No memory allocation: the caller gives the work memory. No file, network, clock or environment access.
A number that a source measured or chose is data in spec/ with its citation. Never write one from memory.
Copy no sentence and no page of a source. A fetched document goes to docs/sources/ and is never in the package.
A function specification is spec/functions/<name>.yaml. Other data files in spec/ end in .tsv or .md, never in .yaml.
Each language is a folder of this repository. A language task may change its folder, tools/ and the files that it names.
README.md is for users of the library: plain words, examples that run, nothing about the development work.
The folder python/ is the Python package; its tests are `unittest` files that tools/gate.sh runs with the library from the C build.
The folder go/ is the Go package; tools/gen_go.py writes go/table.go and go/named.go, and tools/gate.sh runs gofmt, go vet, golangci-lint (go/.golangci.yml) and go test -race.
The folder excel/ is the Excel add-in (Office.js, TypeScript); tools/gen_excel.py writes functions.json, manifest.xml, src/registry.ts and README.md, and tools/gate.sh runs tsc, eslint and the Node replay.
The folder perl/ is the Perl distribution Math-RiceMath-Constants (FFI::Platypus over the C library); tools/gen_perl.py writes perl/lib/Math/RiceMath/Constants/Named.pm and perl/README.md, and tools/gate.sh runs perl -c, perlcritic, podchecker and prove.
The folder excel-xll/ is the Excel XLL add-in (workspace member `ricemath-constants-xll`); `unsafe` is only in excel-xll/src/xl.rs at the Excel boundary, each time with a `// SAFETY:` comment, and tools/gate.sh builds it for x86_64-pc-windows-gnu and replays the fixtures through the exports.
The folder matlab/ is the MATLAB and Octave package; tools/gen_matlab.py writes its MEX gateway and .m files, and tools/gate.sh runs its tests under Octave.
The folder csharp/ is the C# package `RiceMath.Constants` (`LibraryImport` over the C library); its tests are a console program that tools/gate.sh runs with `dotnet`.
The folder ada/ is the Ada library (Alire crate `ricemath_constants`); tools/gate.sh runs tools/ada_gate.sh. Its page ada/README.md is for users only; tests/ada_page.rs compiles its example and names no work of the repository.
The folder java/ is the Java package `com.ricemath.constants` (Foreign Function and Memory API, Java 22 or later, no JNI); its tests are plain Java programs that tools/gate.sh runs with `java --enable-native-access=ALL-UNNAMED`.
The folders kotlin/, php/, swift/ and vb/ are for the packages of those languages: each has its package, its tests, its page and its own `gate.sh` (tools/gate.sh runs it when it exists); a task of one language changes only its folder and its generator in tools/.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME`
(std::process::Command, current_dir CARGO_MANIFEST_DIR); it uses no `include_str!` and no read_to_string of a joined file,
because `cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

`tools/random_check.py` draws fresh C inputs at each gate run; repeat failures with `RICEMATH_RANDOM_SEED` (see `docs/random-input-check.md`).
