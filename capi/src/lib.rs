//! C boundary of `ricemath-constants`. Each public function is exported as `rm_constants_<name>`.
//!
//! The header is `capi/include/ricemath_constants.h`; `tools/gen_capi.py` writes it from this source.
//! Every function returns an `i32` status (0 is success). The last argument is an optional detail
//! struct. There is no thread-local state, no allocation and no panic path.
//!
//! `unsafe` is used only here at the C boundary, each time with a `// SAFETY:` comment.
// A C caller owns the pointers; the exports are plain `extern "C"` functions and check each pointer.
#![expect(
    clippy::not_unsafe_ptr_arg_deref,
    reason = "a C caller owns the pointers"
)]

use core::ffi::c_char;
use ricemath_constants::Constant;

/// Status: success.
pub const RM_CONSTANTS_OK: i32 = 0;
/// Status: an input is not valid (also an unknown constant index or year, an unknown key or text).
pub const RM_CONSTANTS_INVALID_INPUT: i32 = 1;
/// Status: the caller buffer is too small.
pub const RM_CONSTANTS_LENGTH: i32 = 2;
/// Status: a number does not fit the C type.
pub const RM_CONSTANTS_OVERFLOW: i32 = 3;
/// Status: a required pointer is null.
pub const RM_CONSTANTS_NULL_POINTER: i32 = 4;
/// Status: an internal fault.
pub const RM_CONSTANTS_INTERNAL: i32 = 5;

/// Size of the argument field of the detail struct, with the final 0.
pub const ARGUMENT_SIZE: usize = 32;
/// Size of the reason field of the detail struct, with the final 0.
pub const REASON_SIZE: usize = 96;

/// The detail of an error. It is written only when an export fails and the pointer is not null.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct rm_constants_detail {
    /// The status kind (the same as the return value).
    pub kind: i32,
    /// The name of the argument, as text with a final 0.
    pub argument: [c_char; ARGUMENT_SIZE],
    /// The reason, as text with a final 0.
    pub reason: [c_char; REASON_SIZE],
}

fn put<const N: usize>(dest: &mut [c_char; N], text: &str) {
    let mut n = 0;
    for (d, b) in dest.iter_mut().take(N - 1).zip(text.bytes()) {
        // Keep ASCII only, so a cut never splits a character.
        *d = if b.is_ascii() {
            c_char::from_ne_bytes([b])
        } else {
            c_char::from_ne_bytes(*b"?")
        };
        n += 1;
    }
    if let Some(d) = dest.get_mut(n) {
        *d = 0;
    }
}

/// Reports an error: fills the detail when there is one, and gives the kind back.
fn fail(detail: *mut rm_constants_detail, kind: i32, argument: &str, reason: &str) -> i32 {
    if !detail.is_null() {
        // SAFETY: the pointer is not null and the C caller promises that it points to a writable detail struct.
        let d = unsafe { &mut *detail };
        d.kind = kind;
        put(&mut d.argument, argument);
        put(&mut d.reason, reason);
    }
    kind
}

fn null(detail: *mut rm_constants_detail, argument: &str) -> i32 {
    fail(
        detail,
        RM_CONSTANTS_NULL_POINTER,
        argument,
        "the pointer is null",
    )
}

fn from_error(detail: *mut rm_constants_detail, e: ricemath_constants::Error) -> i32 {
    match e {
        ricemath_constants::Error::NotFinite { input } => fail(
            detail,
            RM_CONSTANTS_INVALID_INPUT,
            input,
            "the argument is NaN or infinite",
        ),
        ricemath_constants::Error::OutOfRange { input, rule } => {
            fail(detail, RM_CONSTANTS_INVALID_INPUT, input, rule)
        }
        _ => fail(
            detail,
            RM_CONSTANTS_INTERNAL,
            "",
            "an error that the C library does not know",
        ),
    }
}

fn constant(c: u32, detail: *mut rm_constants_detail) -> Result<Constant, i32> {
    Constant::ALL.get(c as usize).copied().ok_or_else(|| {
        fail(
            detail,
            RM_CONSTANTS_INVALID_INPUT,
            "c",
            "the constant index is not below the count of `rm_constants_list`",
        )
    })
}

/// Writes one value to a checked pointer.
fn store<T>(out: *mut T, v: T) {
    // SAFETY: the caller of this helper checked that `out` is not null; the C caller promises that it is writable.
    unsafe { out.write(v) };
}

fn text<'a>(
    p: *const c_char,
    len: usize,
    argument: &str,
    detail: *mut rm_constants_detail,
) -> Result<&'a str, i32> {
    if p.is_null() {
        if len == 0 {
            return Ok("");
        }
        return Err(null(detail, argument));
    }
    // SAFETY: the pointer is not null and the C caller promises `len` readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(p.cast::<u8>(), len) };
    core::str::from_utf8(bytes).map_err(|_| {
        fail(
            detail,
            RM_CONSTANTS_INVALID_INPUT,
            argument,
            "the text is not valid UTF-8",
        )
    })
}

/// Copies a text and its final 0 into the caller buffer. `needed` gets the size with the final 0.
/// On a buffer that is too small, only `needed` is written (its purpose), and the buffer is unchanged.
fn give_text(
    s: &str,
    buf: *mut c_char,
    buf_len: usize,
    needed: *mut usize,
    detail: *mut rm_constants_detail,
) -> i32 {
    if needed.is_null() {
        return null(detail, "needed");
    }
    if buf.is_null() && buf_len != 0 {
        return null(detail, "buf");
    }
    let size = s.len().saturating_add(1);
    store(needed, size);
    if buf_len < size {
        return fail(
            detail,
            RM_CONSTANTS_LENGTH,
            "buf_len",
            "the buffer is smaller than `needed`",
        );
    }
    // SAFETY: `buf` is not null (buf_len >= size >= 1) and the C caller promises `buf_len` writable bytes.
    let dest = unsafe { core::slice::from_raw_parts_mut(buf.cast::<u8>(), size) };
    for (d, b) in dest.iter_mut().zip(s.bytes().chain(core::iter::once(0))) {
        *d = b;
    }
    RM_CONSTANTS_OK
}

macro_rules! check {
    ($detail:expr, $($p:ident),+) => {
        $( if $p.is_null() { return null($detail, stringify!($p)); } )+
    };
}

<<<<<<< HEAD
mod batch;
pub use batch::*;
=======
mod number_forms;
pub use number_forms::*;

>>>>>>> db88c729eab07e8d95550c59bc5d8214a28c18aa
mod named;
pub use named::*;

macro_rules! by_constant_f64 {
    ($(#[$m:meta])* $name:ident, $f:path) => {
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(c: u32, out: *mut f64, detail: *mut rm_constants_detail) -> i32 {
            check!(detail, out);
            match constant(c, detail) {
                Ok(k) => { store(out, $f(k)); RM_CONSTANTS_OK }
                Err(e) => e,
            }
        }
    };
}

by_constant_f64!(
    /// The value of a constant, in the unit of `rm_constants_unit`.
    rm_constants_value,
    ricemath_constants::value
);
by_constant_f64!(
    /// The standard uncertainty of a constant. It is 0 for an exact constant.
    rm_constants_uncertainty,
    ricemath_constants::uncertainty
);
by_constant_f64!(
    /// The relative standard uncertainty of a constant, with no unit.
    rm_constants_relative_uncertainty,
    ricemath_constants::relative_uncertainty
);

/// 1 in `out` when the constant is exact, else 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_is_exact(
    c: u32,
    out: *mut i32,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    match constant(c, detail) {
        Ok(k) => {
            store(out, i32::from(ricemath_constants::is_exact(k)));
            RM_CONSTANTS_OK
        }
        Err(e) => e,
    }
}

/// The value and the standard uncertainty of a constant.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_measured(
    c: u32,
    value: *mut f64,
    std_dev: *mut f64,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, value, std_dev);
    match constant(c, detail) {
        Ok(k) => {
            let m = ricemath_constants::measured(k);
            store(value, m.value());
            store(std_dev, m.std_dev());
            RM_CONSTANTS_OK
        }
        Err(e) => e,
    }
}

macro_rules! by_constant_text {
    ($(#[$m:meta])* $name:ident, $f:path) => {
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(c: u32, buf: *mut c_char, buf_len: usize, needed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
            match constant(c, detail) {
                Ok(k) => give_text($f(k), buf, buf_len, needed, detail),
                Err(e) => e,
            }
        }
    };
}

by_constant_text!(
    /// The unit as text (`m s-1`; a number with no unit gives `1`). Text goes to the caller buffer.
    rm_constants_unit,
    ricemath_constants::unit
);
by_constant_text!(
    /// The name of a constant in plain words. Text goes to the caller buffer.
    rm_constants_name,
    ricemath_constants::name
);
by_constant_text!(
    /// The key of a constant in snake case. Text goes to the caller buffer.
    rm_constants_key,
    ricemath_constants::key
);

/// Finds a constant by key, symbol or name. The text is a pointer and a length (no final 0 needed).
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_find(
    text_ptr: *const c_char,
    text_len: usize,
    out: *mut u32,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    let t = match text(text_ptr, text_len, "text", detail) {
        Ok(t) => t,
        Err(e) => return e,
    };
    match ricemath_constants::find(t) {
        Ok(k) => {
            store(out, k as u32);
            RM_CONSTANTS_OK
        }
        Err(e) => lookup_error(detail, &e),
    }
}

/// Finds a constant by its exact key (case-sensitive).
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_from_key(
    text_ptr: *const c_char,
    text_len: usize,
    out: *mut u32,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    let t = match text(text_ptr, text_len, "key_text", detail) {
        Ok(t) => t,
        Err(e) => return e,
    };
    match ricemath_constants::from_key(t) {
        Ok(k) => {
            store(out, k as u32);
            RM_CONSTANTS_OK
        }
        Err(e) => lookup_error(detail, &e),
    }
}

fn lookup_error(detail: *mut rm_constants_detail, e: &ricemath_constants::LookupError<'_>) -> i32 {
    use ricemath_constants::LookupError;
    match e {
        LookupError::NotFound { .. } => fail(
            detail,
            RM_CONSTANTS_INVALID_INPUT,
            "text",
            "no constant has this key, symbol or name",
        ),
        LookupError::Ambiguous { .. } => fail(
            detail,
            RM_CONSTANTS_INVALID_INPUT,
            "text",
            "the text is a symbol of two constants",
        ),
        _ => fail(
            detail,
            RM_CONSTANTS_INTERNAL,
            "text",
            "an error that the C library does not know",
        ),
    }
}

/// Writes the indexes of the constants that match the text into `out` and gives the count in `count`.
/// It stops when `out` is full. An empty text matches every constant.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_search(
    text_ptr: *const c_char,
    text_len: usize,
    out: *mut u32,
    out_len: usize,
    count: *mut usize,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, count);
    if out.is_null() && out_len != 0 {
        return null(detail, "out");
    }
    let t = match text(text_ptr, text_len, "text", detail) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let mut found = [Constant::SpeedOfLight; Constant::ALL.len()];
    let room = out_len.min(found.len());
    let n = match found.get_mut(..room) {
        Some(s) => ricemath_constants::search(t, s),
        None => {
            return fail(
                detail,
                RM_CONSTANTS_INTERNAL,
                "out_len",
                "the slice is not valid",
            );
        }
    };
    for (i, k) in found.iter().take(n).enumerate() {
        // SAFETY: `i < n <= room <= out_len`, `out` is not null when `out_len > 0`, and the C caller promises `out_len` writable items.
        let slot = unsafe { out.add(i) };
        // SAFETY: `slot` is the item just checked above and is writable.
        unsafe { slot.write(*k as u32) };
    }
    store(count, n);
    RM_CONSTANTS_OK
}

/// Writes the indexes of all constants, in the order of the table. `count` gets the number of constants;
/// when `out_len` is smaller, the status is LENGTH and `out` is unchanged.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_list(
    out: *mut u32,
    out_len: usize,
    count: *mut usize,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, count);
    let n = ricemath_constants::list().count();
    if out.is_null() && out_len != 0 {
        return null(detail, "out");
    }
    store(count, n);
    if out_len < n {
        return fail(
            detail,
            RM_CONSTANTS_LENGTH,
            "out_len",
            "the array is smaller than `count`",
        );
    }
    for (i, k) in ricemath_constants::list().enumerate() {
        // SAFETY: `i < n <= out_len`, `out` is not null here, and the C caller promises `out_len` writable items.
        let slot = unsafe { out.add(i) };
        // SAFETY: `slot` is the item just checked above and is writable.
        unsafe { slot.write(k as u32) };
    }
    RM_CONSTANTS_OK
}

/// The year of the CODATA adjustment of the main table.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_codata_year(out: *mut u16, detail: *mut rm_constants_detail) -> i32 {
    check!(detail, out);
    store(out, ricemath_constants::codata_year());
    RM_CONSTANTS_OK
}

/// Writes the years of the adjustments that the library has, from the oldest. `count` gets their number;
/// when `out_len` is smaller, the status is LENGTH and `out` is unchanged.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_years(
    out: *mut u16,
    out_len: usize,
    count: *mut usize,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, count);
    let ys = ricemath_constants::years();
    if out.is_null() && out_len != 0 {
        return null(detail, "out");
    }
    store(count, ys.len());
    if out_len < ys.len() {
        return fail(
            detail,
            RM_CONSTANTS_LENGTH,
            "out_len",
            "the array is smaller than `count`",
        );
    }
    for (i, y) in ys.iter().enumerate() {
        // SAFETY: `i < ys.len() <= out_len`, `out` is not null here, and the C caller promises `out_len` writable items.
        let slot = unsafe { out.add(i) };
        // SAFETY: `slot` is the item just checked above and is writable.
        unsafe { slot.write(*y) };
    }
    RM_CONSTANTS_OK
}

/// The value of a constant in the adjustment of `year`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_value_in(
    c: u32,
    year: u16,
    out: *mut f64,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    let k = match constant(c, detail) {
        Ok(k) => k,
        Err(e) => return e,
    };
    match ricemath_constants::value_in(k, year) {
        Ok(v) => {
            store(out, v);
            RM_CONSTANTS_OK
        }
        Err(e) => from_error(detail, e),
    }
}

/// The value and the standard uncertainty of a constant in the adjustment of `year`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_measured_in(
    c: u32,
    year: u16,
    value: *mut f64,
    std_dev: *mut f64,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, value, std_dev);
    let k = match constant(c, detail) {
        Ok(k) => k,
        Err(e) => return e,
    };
    match ricemath_constants::measured_in(k, year) {
        Ok(m) => {
            store(value, m.value());
            store(std_dev, m.std_dev());
            RM_CONSTANTS_OK
        }
        Err(e) => from_error(detail, e),
    }
}

/// 1 in `out` when the constant is exact in the adjustment of `year`, else 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_is_exact_in(
    c: u32,
    year: u16,
    out: *mut i32,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    let k = match constant(c, detail) {
        Ok(k) => k,
        Err(e) => return e,
    };
    match ricemath_constants::is_exact_in(k, year) {
        Ok(v) => {
            store(out, i32::from(v));
            RM_CONSTANTS_OK
        }
        Err(e) => from_error(detail, e),
    }
}

/// The change of a constant between two adjustments, in units of the earlier standard uncertainty.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_change_in_sigma(
    c: u32,
    from_year: u16,
    to_year: u16,
    out: *mut f64,
    detail: *mut rm_constants_detail,
) -> i32 {
    check!(detail, out);
    let k = match constant(c, detail) {
        Ok(k) => k,
        Err(e) => return e,
    };
    match ricemath_constants::change_in_sigma(k, from_year, to_year) {
        Ok(v) => {
            store(out, v);
            RM_CONSTANTS_OK
        }
        Err(e) => from_error(detail, e),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the checked result is rounded once to the C float type"
)]
fn check_single(value: f64, detail: *mut rm_constants_detail) -> Result<f32, i32> {
    if !value.is_finite() || value.abs() > f64::from(f32::MAX) {
        return Err(fail(
            detail,
            RM_CONSTANTS_OVERFLOW,
            "out",
            "the result does not fit float",
        ));
    }
    Ok(value as f32)
}

#[cfg(test)]
mod number_form_edges {
    #[test]
    fn float_overflow_is_an_error() {
        let detail = core::ptr::null_mut();
        for value in [f64::MAX, -f64::MAX, f64::INFINITY, f64::NAN] {
            assert_eq!(
                super::check_single(value, detail),
                Err(super::RM_CONSTANTS_OVERFLOW)
            );
        }
        assert_eq!(
            super::check_single(f64::from(f32::MAX), detail).map(f32::to_bits),
            Ok(f32::MAX.to_bits())
        );
    }
}
