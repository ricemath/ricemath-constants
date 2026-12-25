# Bibliography register

Every public function shows its source and its method. `tools/bibliography.py --check` runs in `tools/gate.sh`; `--write` makes the generated files (`works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc, the `- Sources:` lines of `docs/pages/functions.md` and the counts line of `README.md`).

- `works.toml`: one table for each work, named by first author and year (`[mohr2024]`). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` says where the data were checked and the date, or `no`.
- `functions.toml`: one table for each public function (`["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type). Keys: `kind` (published, textbook, derived, definition, algorithm, constants, same-as), `method` (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`), `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A same-as entry has `of` (the plain function) and no refs.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation, the steps the code does, the valid range and errors, the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is a definition or derived (with the definition or a full derivation in its section), or has one ref with a locator and `read` direct or via, or is same-as a complete function. A work that nobody read has `read: none` and `locator: "missing"`. A function whose only source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25"; none of the functions of this register is in that case.

Covered modules: see `MODULES` in the tool (lib, lookup, named, uncertain, years). Add a module when its row is done.
