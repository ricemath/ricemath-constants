//! The types of the uncertainty rules: a measured number, a result with its standard deviation, and the warnings.
//!
//! The measured-value types are shared by the ricemath libraries: they come from `ricemath-core`
//! (`num_core::measured`). This library keeps its own error enum.

use crate::error::Error;
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// The error of the forms with uncertainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The name of the input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// The reason.
        reason: &'static str,
    },
    /// An output is not available.
    Unavailable(Unavailable),
    /// The plain error of the function.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        UncertainError::Plain(error)
    }
}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(error: num_core::measured::UncertainError) -> Self {
        match error {
            num_core::measured::UncertainError::BadStdDev { input } => {
                UncertainError::BadStdDev { input }
            }
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                UncertainError::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => UncertainError::Unavailable(u),
            // The shared enum is `non_exhaustive`: a new kind is a bad correlation input of no known reason.
            _ => UncertainError::BadCorrelation {
                reason: "is not valid",
            },
        }
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UncertainError::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            UncertainError::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            UncertainError::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            UncertainError::Unavailable(u) => u.fmt(f),
            UncertainError::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input.
    pub gradient: [T; N],
}

/// The result of a `_budget` form.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Budget<T> {
    /// The value.
    pub value: T,
    /// The part from the inputs.
    pub from_inputs: T,
    /// The part from the settings.
    pub from_settings: T,
    /// The intrinsic scatter.
    pub scatter: T,
    /// The square root of the sum of the squares of the three parts.
    pub total: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}
