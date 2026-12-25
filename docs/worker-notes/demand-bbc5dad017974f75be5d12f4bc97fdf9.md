Plan: Ada port in ada/ (alire.toml, gpr, src), generator tools/gen_ada.py writes generated tables (reusing gen_table.py logic), Rust test tests/ada_package.rs checks criteria, Ada smoke test in ada/tests.
No Cargo members line: the Ada crate has no Cargo.toml, so a member would break cargo.
- start: read AGENTS/PLAN/src; gnat 14, gprbuild, alr present.
- gen_ada.py and Ada lib written; fixing compile errors; next ada test, rust test, features
- Ada lib builds clean, 6 rust tests pass; running gate; no Cargo members line (Ada crate has no Cargo.toml)
