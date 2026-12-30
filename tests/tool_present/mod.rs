//! Shared by the tests that need a program outside the repository.
//! When the program does not start, the test prints `SKIP: NAME is not installed` and ends.
//! With `RICEMATH_REPO_TESTS=1` (set by tools/gate.sh) a missing program is an error.

use std::process::{Command, Stdio};

/// True when `program` starts. Call it first in a test and return when it gives false.
pub(crate) fn tool_present(program: &str, arg: &str) -> bool {
    let starts = Command::new(program)
        .arg(arg)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok();
    if starts {
        return true;
    }
    assert!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "{program} is not installed (RICEMATH_REPO_TESTS=1)"
    );
    println!("SKIP: {program} is not installed");
    false
}
