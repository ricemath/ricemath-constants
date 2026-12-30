# Release 0.1.0

A person publishes the first release, one registry after the other. This page gives the order, the tag and the command of each registry, the check after each one, and what to do when one fails. Before the first tag, all files of the repository say 0.1.0 (tests/release_versions.rs) and `tools/gate.sh` ends with GATE GREEN.

## Blocker

The crate `ricemath-constants` depends on `ricemath-core` 0.1.3 (alias `num_core`). Today the repository takes it from `vendor/generated/num-core/` with `[patch.crates-io]`, and crates.io has only 0.1.0 to 0.1.2 of `ricemath-core`. So `cargo package --offline --locked -p ricemath-constants` and `cargo publish` fail ("failed to select a version for the requirement `ricemath-core = "^0.1.3"`"). Publish `ricemath-core` 0.1.3 first, then drop the patch. The registries that use the C library (C archives, PyPI) do not wait for this.

The line `publish = false` in the root `Cargo.toml` guards the development branch; the release copy on `main` removes this line, and nothing else removes it.

## Order

| Step | Registry | Tag | Command |
| --- | --- | --- | --- |
| 1 | crates.io | `v0.1.0` | `git tag v0.1.0 && git push origin v0.1.0` (the workflow `release` publishes with trusted publishing) |
| 2 | C archives (GitHub release assets) | `c-v0.1.0` | `git tag c-v0.1.0 && git push origin c-v0.1.0` |
| 3 | PyPI | `py-v0.1.0` | `git tag py-v0.1.0 && git push origin py-v0.1.0` (the workflow `wheels`) |
| 4 | npm | none (no workflow) | `npm publish --access public` in `wasm/js/`, after `wasm/js` is built |
| 5 | Go | `go/v0.1.0` | `git tag go/v0.1.0 && git push origin go/v0.1.0` (the Go proxy reads the tag) |

## Workflows that a `v*` tag starts

A tag `v0.1.0` starts each workflow whose `on:` part has the tag `v*`:

- `release` (file release.yml): gate, tag check, crates.io publish.
- `release-ci` (file release-ci.yml): release checks.
- `C archives` (file c-release.yml): builds the C archives (its tags are `v*` and `c-v*`).
- `gate` (file ci.yml): its tags are `**`, so every tag starts it.

The tags `py-v0.1.0` and `go/v0.1.0` start `gate`; `py-v0.1.0` also starts `wheels`.

## Check after each release

- crates.io: `cargo info ricemath-constants` shows 0.1.0; in a new folder, `cargo add ricemath-constants` and build a program that calls `ricemath_constants::value`.
- C archives: download the archive of the release, unpack it, compile the example against the header and run it.
- PyPI: in a new virtual environment, `pip install pyrmathconstants==0.1.0` and `python -c "import pyrmathconstants"`.
- npm: in a new folder, `npm install @ricemath/constants@0.1.0` and import it in Node.
- Go: in a new module, `go get github.com/ricemath/ricemath-constants/go@v0.1.0` and run a program.

## When one registry fails

When a registry fails after another one has the version:

1. Never delete a tag that a registry has used, and never reuse a version number.
2. Fix the cause in a new commit. When the failed registry took nothing, run its step again from the same tag.
3. When the failed registry took a part of the version, or the files were wrong, leave the other registries as they are, make version 0.1.1 for all files, and publish it to all registries (yank the bad version when the registry allows).
