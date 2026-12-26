//! Search by key, symbol or name, and the list of all constants.
#![expect(
    clippy::indexing_slicing,
    reason = "the loop writes into the caller buffer below its checked length"
)]

use crate::table_2022::Constant;
use crate::{key, name};
use core::fmt;

const ALIASES: &str = include_str!("../spec/aliases.tsv");

/// The error of a search. It names the text that the caller gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LookupError<'a> {
    /// No constant has this key, symbol or name.
    NotFound {
        /// The text of the caller.
        text: &'a str,
    },
    /// The text is a symbol of two constants.
    Ambiguous {
        /// The text of the caller.
        text: &'a str,
        /// The key of the first constant.
        first: &'static str,
        /// The key of the second constant.
        second: &'static str,
    },
}

impl fmt::Display for LookupError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LookupError::NotFound { text } => write!(f, "`text` has no constant: {text:?}"),
            LookupError::Ambiguous {
                text,
                first,
                second,
            } => {
                write!(
                    f,
                    "`text` is ambiguous: {text:?} is `{first}` and `{second}`"
                )
            }
        }
    }
}

impl core::error::Error for LookupError<'_> {}

/// Compares two texts without regard to ASCII case.
fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn by_key(text: &str) -> Option<Constant> {
    Constant::ALL.iter().copied().find(|c| same(key(*c), text))
}

fn by_name(text: &str) -> Option<Constant> {
    Constant::ALL.iter().copied().find(|c| same(name(*c), text))
}

/// Rows of an alias table whose alias equals `text` and whose kind is `kind`.
/// Gives the first constant, or an error when two different keys share the alias.
fn by_alias<'a>(
    table: &'static str,
    text: &'a str,
    kind: &str,
) -> Result<Option<Constant>, LookupError<'a>> {
    let mut found: Option<(&'static str, Constant)> = None;
    for line in table.lines().skip(1) {
        let mut f = line.split('\t');
        let (Some(alias), Some(k), Some(kd)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        if kd != kind || !same(alias, text) {
            continue;
        }
        let Some(c) = Constant::ALL.iter().copied().find(|c| key(*c) == k) else {
            continue;
        };
        match found {
            Some((first, _)) if first != k => {
                return Err(LookupError::Ambiguous {
                    text,
                    first,
                    second: key(c),
                });
            }
            Some(_) => {}
            None => found = Some((key(c), c)),
        }
    }
    Ok(found.map(|(_, c)| c))
}

pub(crate) fn find_in<'a>(table: &'static str, text: &'a str) -> Result<Constant, LookupError<'a>> {
    if let Some(c) = by_key(text) {
        return Ok(c);
    }
    if let Some(c) = by_alias(table, text, "symbol")? {
        return Ok(c);
    }
    if let Some(c) = by_name(text) {
        return Ok(c);
    }
    if let Some(c) = by_alias(table, text, "name")? {
        return Ok(c);
    }
    Err(LookupError::NotFound { text })
}

/// Finds a constant by exact key, then by symbol, then by name, without regard to case.
///
/// Valid range: any text.
///
/// # Errors
/// [`LookupError::NotFound`] names the text; [`LookupError::Ambiguous`]
/// names both keys of a symbol with two meanings. No input makes it panic.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lookup.md#find`.
///
/// # Examples
/// ```
/// use ricemath_constants::{find, Constant};
/// assert_eq!(find("c"), Ok(Constant::SpeedOfLight));
/// assert_eq!(find("K_B"), Ok(Constant::BoltzmannConstant));
/// assert!(find("nothing").is_err());
/// ```
pub fn find(text: &str) -> Result<Constant, LookupError<'_>> {
    find_in(ALIASES, text)
}

/// Finds a constant by its exact key (case-sensitive).
///
/// Valid range: any text.
///
/// # Errors
/// [`LookupError::NotFound`] names the text.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lookup.md#from_key`.
///
/// # Examples
/// ```
/// use ricemath_constants::{from_key, Constant};
/// assert_eq!(from_key("planck"), Ok(Constant::Planck));
/// assert!(from_key("Planck").is_err());
/// ```
pub fn from_key(key_text: &str) -> Result<Constant, LookupError<'_>> {
    Constant::ALL
        .iter()
        .copied()
        .find(|c| key(*c) == key_text)
        .ok_or(LookupError::NotFound { text: key_text })
}

/// Writes the constants whose key, name or alias contains `text` (without regard to case) into `out`.
/// It gives the number written. It stops when `out` is full. An empty text matches every constant.
///
/// Valid range: any text and any slice, also an empty slice. Errors: none.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lookup.md#search`.
///
/// # Examples
/// ```
/// use ricemath_constants::{search, Constant};
/// let mut out = [Constant::SpeedOfLight; 32];
/// let n = search("neutron mass", &mut out);
/// assert!((1..=32).contains(&n));
/// assert!(out[..n].contains(&Constant::NeutronMass));
/// ```
pub fn search(text: &str, out: &mut [Constant]) -> usize {
    let mut n = 0;
    for c in Constant::ALL {
        if n == out.len() {
            break;
        }
        if contains(key(c), text) || contains(name(c), text) || has_alias(c, text) {
            out[n] = c;
            n += 1;
        }
    }
    n
}

fn contains(hay: &str, needle: &str) -> bool {
    let (h, n) = (hay.as_bytes(), needle.as_bytes());
    n.is_empty() || h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

fn has_alias(c: Constant, text: &str) -> bool {
    ALIASES.lines().skip(1).any(|line| {
        let mut f = line.split('\t');
        matches!((f.next(), f.next()), (Some(a), Some(k)) if k == key(c) && contains(a, text))
    })
}

/// An iterator over all constants, in the order of the table.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lookup.md#list`.
///
/// # Examples
/// ```
/// use ricemath_constants::list;
/// assert_eq!(list().count(), 226);
/// ```
pub fn list() -> impl Iterator<Item = Constant> {
    Constant::ALL.into_iter()
}

/// The year of the CODATA adjustment of the table.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lookup.md#codata_year`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_constants::codata_year(), 2022);
/// ```
#[must_use]
pub const fn codata_year() -> u16 {
    2022
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_symbol_with_two_meanings_names_both_keys() {
        let table = "alias\tkey\tkind\nx\tplanck\tsymbol\nX\thbar\tsymbol\n";
        let e = find_in(table, "x").unwrap_err();
        assert_eq!(
            e,
            LookupError::Ambiguous {
                text: "x",
                first: "planck",
                second: "hbar"
            }
        );
    }
}
