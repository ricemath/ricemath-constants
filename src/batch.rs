//! Table calls into caller-owned output slices. Each row calls the scalar function.
//!
//! Length errors leave the output unchanged. All rows are evaluated on an element
//! error: failed rows receive NaN and the first error and its index are returned.
//! Constants and years are typed integers, so no input can be NaN or infinite.

use crate::{Constant, Error};
use core::fmt;

/// A mismatched slice length or the first scalar error in a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice does not have the number of constant identifiers.
    Length {
        /// The slice argument.
        input: &'static str,
        /// Required length.
        expected: usize,
        /// Supplied length.
        actual: usize,
    },
    /// The first failing row. All failed rows have NaN outputs.
    Element {
        /// Zero-based row index.
        index: usize,
        /// The unchanged scalar error.
        error: Error,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                input,
                expected,
                actual,
            } => write!(f, "`{input}` has length {actual}, expected {expected}"),
            Self::Element { index, error } => write!(f, "row {index}: {error}"),
        }
    }
}

impl core::error::Error for BatchError {}

fn length(input: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if actual == expected {
        Ok(())
    } else {
        Err(BatchError::Length {
            input,
            expected,
            actual,
        })
    }
}

fn write_rows(
    rows: impl Iterator<Item = Result<f64, Error>>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    let mut first = Ok(());
    for (index, (row, dest)) in rows.zip(out).enumerate() {
        match row {
            Ok(value) => *dest = value,
            Err(error) => {
                *dest = f64::NAN;
                if first.is_ok() {
                    first = Err(BatchError::Element { index, error });
                }
            }
        }
    }
    first
}

/// Values of constants, bit for bit as [`crate::value`]. Units follow each constant.
///
/// # Errors
/// Returns [`BatchError::Length`] for unequal lengths, without writing the output.
/// Method: `docs/methods/batch.md#value_batch`.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/batch.md#value_batch`.
pub fn value_batch(c: &[Constant], out: &mut [f64]) -> Result<(), BatchError> {
    length("out", c.len(), out.len())?;
    write_rows(c.iter().map(|&c| Ok(crate::value(c))), out)
}

/// Standard uncertainties, bit for bit as [`crate::uncertainty`]. Units follow each constant.
///
/// # Errors
/// Returns [`BatchError::Length`] for unequal lengths, without writing the output.
/// Method: `docs/methods/batch.md#uncertainty_batch`.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/batch.md#uncertainty_batch`.
pub fn uncertainty_batch(c: &[Constant], out: &mut [f64]) -> Result<(), BatchError> {
    length("out", c.len(), out.len())?;
    write_rows(c.iter().map(|&c| Ok(crate::uncertainty(c))), out)
}

/// Relative uncertainties, bit for bit as [`crate::relative_uncertainty`], with no unit.
///
/// # Errors
/// Returns [`BatchError::Length`] for unequal lengths, without writing the output.
/// Method: `docs/methods/batch.md#relative_uncertainty_batch`.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/batch.md#relative_uncertainty_batch`.
pub fn relative_uncertainty_batch(c: &[Constant], out: &mut [f64]) -> Result<(), BatchError> {
    length("out", c.len(), out.len())?;
    write_rows(c.iter().map(|&c| Ok(crate::relative_uncertainty(c))), out)
}

/// Adjustment values, bit for bit as [`crate::value_in`]. Units follow each constant.
///
/// # Errors
/// Unequal lengths leave the output unchanged. Invalid rows get NaN; the first
/// scalar error is returned with its index after all rows have been written.
/// Method: `docs/methods/batch.md#value_in_batch`.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/batch.md#value_in_batch`.
pub fn value_in_batch(c: &[Constant], year: &[u16], out: &mut [f64]) -> Result<(), BatchError> {
    length("year", c.len(), year.len())?;
    length("out", c.len(), out.len())?;
    write_rows(
        c.iter().zip(year).map(|(&c, &y)| crate::value_in(c, y)),
        out,
    )
}

/// Changes in standard uncertainty units, bit for bit as [`crate::change_in_sigma`].
///
/// # Errors
/// Unequal lengths leave the output unchanged. Invalid rows get NaN; the first
/// scalar error is returned with its index after all rows have been written.
/// Method: `docs/methods/batch.md#change_in_sigma_batch`.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/batch.md#change_in_sigma_batch`.
pub fn change_in_sigma_batch(
    c: &[Constant],
    from_year: &[u16],
    to_year: &[u16],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("from_year", c.len(), from_year.len())?;
    length("to_year", c.len(), to_year.len())?;
    length("out", c.len(), out.len())?;
    write_rows(
        c.iter()
            .zip(from_year)
            .zip(to_year)
            .map(|((&c, &from), &to)| crate::change_in_sigma(c, from, to)),
        out,
    )
}
