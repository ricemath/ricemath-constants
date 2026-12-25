//! The plain error type of the library.

use core::fmt;

/// The error of a function. It names the argument and the rule that the input broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The argument is NaN or infinite.
    NotFinite {
        /// The name of the argument.
        input: &'static str,
    },
    /// The argument is outside the valid range.
    OutOfRange {
        /// The name of the argument.
        input: &'static str,
        /// The rule that the argument broke.
        rule: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFinite { input } => write!(f, "`{input}` is NaN or infinite"),
            Error::OutOfRange { input, rule } => write!(f, "`{input}` is out of range: {rule}"),
        }
    }
}

impl core::error::Error for Error {}
