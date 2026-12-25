//! The types of the uncertainty rules: a measured number, a result with its standard deviation, and the warnings.

use crate::error::Error;
use core::fmt;

/// A measured number: a value and its standard deviation. A standard deviation of 0 is an exact number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl Measured<f64> {
    /// Makes a measured number.
    ///
    /// The value is not checked: the function that receives it checks the range.
    ///
    /// # Errors
    /// `BadStdDev` when `std_dev` is negative, infinite or NaN.
    ///
    /// # References
    ///
    /// Defined by this library (definition); see the method section.
    /// Method: `docs/methods/uncertain.md#measurednew`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_constants::{Measured, UncertainError};
    /// assert_eq!(Measured::new(2.0, 0.5).unwrap().std_dev(), 0.5);
    /// assert!(matches!(Measured::new(2.0, f64::NAN), Err(UncertainError::BadStdDev { .. })));
    /// ```
    pub fn new(value: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes an exact number: its standard deviation is 0.
    ///
    /// # References
    ///
    /// Defined by this library (definition); see the method section.
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    #[must_use]
    pub const fn exact(value: f64) -> Self {
        Self {
            value,
            std_dev: 0.0,
        }
    }

    /// The value.
    ///
    /// # References
    ///
    /// Defined by this library (definition); see the method section.
    /// Method: `docs/methods/uncertain.md#measuredvalue-and-measuredstd_dev`.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// The standard deviation.
    ///
    /// # References
    ///
    /// Defined by this library (definition); see the method section.
    /// Method: `docs/methods/uncertain.md#measuredvalue-and-measuredstd_dev`.
    #[must_use]
    pub const fn std_dev(&self) -> f64 {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
    /// An input is outside the range where the calibration was fitted.
    OutsideCalibration,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
            WarningKind::OutsideCalibration => write!(f, "outside_calibration: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match &self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that cannot be given, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
