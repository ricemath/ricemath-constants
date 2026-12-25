Plan: Ada port in ada/ (alire.toml, gpr, src), generator tools/gen_ada.py writes generated tables (reusing gen_table.py logic), Rust test tests/ada_package.rs checks criteria, Ada smoke test in ada/tests.
No Cargo members line: the Ada crate has no Cargo.toml, so a member would break cargo.
- start: read AGENTS/PLAN/src; gnat 14, gprbuild, alr present.
- gen_ada.py and Ada lib written; fixing compile errors; next ada test, rust test, features
- Ada lib builds clean, 6 rust tests pass; running gate; no Cargo members line (Ada crate has no Cargo.toml)
- 2026-12-25T07:50:48Z launcher: no commit for 60 s; 418 s elapsed. Files changed so far: CHANGELOG.md, ada/alire.toml, ada/ricemath_constants.gpr, ada/src/ricemath_constants-named.ads, ada/src/ricemath_constants.adb, ada/src/ricemath_constants.ads, ada/src/ricemath_constants_aliases.ads, ada/src/ricemath_constants_old.ads, ada/src/ricemath_constants_table.ads, ada/tests/features/ada_generator.feature, ada/tests/features/ada_library.feature, ada/tests/ricemath_constants_tests.gpr.
