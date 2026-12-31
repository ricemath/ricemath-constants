//! Table calls at the C boundary. Input and output memory must not overlap.
use super::{constant, fail, from_error, null, rm_constants_detail, store, RM_CONSTANTS_LENGTH, RM_CONSTANTS_OK};

fn check_len(input: &str, expected: usize, actual: usize, detail: *mut rm_constants_detail) -> Result<(), i32> {
    if expected == actual { Ok(()) } else {
        Err(fail(detail, RM_CONSTANTS_LENGTH, input, "all slice lengths must equal c_len"))
    }
}

fn input<'a, T>(p: *const T, len: usize, name: &str, detail: *mut rm_constants_detail) -> Result<&'a [T], i32> {
    if len == 0 { return Ok(&[]); }
    if p.is_null() { return Err(null(detail, name)); }
    if len > isize::MAX as usize / core::mem::size_of::<T>() {
        return Err(fail(detail, RM_CONSTANTS_LENGTH, name, "slice size exceeds isize::MAX"));
    }
    // SAFETY: non-null pointer, checked byte size; the C caller provides aligned, initialized readable memory for len elements, disjoint from outputs.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}

fn run(
    len: usize, out: *mut f64, out_len: usize, failed: *mut usize,
    detail: *mut rm_constants_detail, mut scalar: impl FnMut(usize, *mut rm_constants_detail) -> Result<f64, i32>,
) -> i32 {
    if let Err(e) = check_len("out_len", len, out_len, detail) { return e; }
    if failed.is_null() { return null(detail, "failed"); }
    if out.is_null() && len != 0 { return null(detail, "out"); }
    if len > isize::MAX as usize / core::mem::size_of::<f64>() {
        return fail(detail, RM_CONSTANTS_LENGTH, "out_len", "slice size exceeds isize::MAX");
    }
    let mut status = RM_CONSTANTS_OK;
    store(failed, usize::MAX);
    for i in 0..len {
        let dest_detail = if status == RM_CONSTANTS_OK { detail } else { core::ptr::null_mut() };
        let value = match scalar(i, dest_detail) {
            Ok(v) => v,
            Err(e) => {
                if status == RM_CONSTANTS_OK { status = e; store(failed, i); }
                f64::NAN
            }
        };
        // SAFETY: out is non-null for nonempty batches and the caller provides out_len aligned writable doubles, disjoint from inputs, failed and detail; i is below that length.
        unsafe { out.add(i).write(value) };
    }
    status
}

/// Values for c_len constant indexes. All lengths must agree; length errors leave outputs unchanged.
/// Failed rows get NaN; failed receives the first failing index, or SIZE_MAX on success.
/// Empty inputs may be NULL. Other pointers must be aligned and valid; all input and output regions must be disjoint.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_value_batch(c: *const u32, c_len: usize, out: *mut f64, out_len: usize, failed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
    let c = match input(c, c_len, "c", detail) { Ok(v) => v, Err(e) => return e };
    run(c_len, out, out_len, failed, detail, |i, d| constant(c[i], d).map(ricemath_constants::value))
}

/// Standard uncertainties. Memory, length and failure rules are those of rm_constants_value_batch.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_uncertainty_batch(c: *const u32, c_len: usize, out: *mut f64, out_len: usize, failed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
    let c = match input(c, c_len, "c", detail) { Ok(v) => v, Err(e) => return e };
    run(c_len, out, out_len, failed, detail, |i, d| constant(c[i], d).map(ricemath_constants::uncertainty))
}

/// Relative uncertainties. Memory, length and failure rules are those of rm_constants_value_batch.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_relative_uncertainty_batch(c: *const u32, c_len: usize, out: *mut f64, out_len: usize, failed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
    let c = match input(c, c_len, "c", detail) { Ok(v) => v, Err(e) => return e };
    run(c_len, out, out_len, failed, detail, |i, d| constant(c[i], d).map(ricemath_constants::relative_uncertainty))
}

/// Adjustment values. Memory, length and failure rules are those of rm_constants_value_batch.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_value_in_batch(c: *const u32, c_len: usize, year: *const u16, year_len: usize, out: *mut f64, out_len: usize, failed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
    if let Err(e) = check_len("year_len", c_len, year_len, detail) { return e; }
    let c = match input(c, c_len, "c", detail) { Ok(v) => v, Err(e) => return e };
    let year = match input(year, year_len, "year", detail) { Ok(v) => v, Err(e) => return e };
    run(c_len, out, out_len, failed, detail, |i, d| {
        constant(c[i], d).and_then(|c| ricemath_constants::value_in(c, year[i]).map_err(|e| from_error(d, e)))
    })
}

/// Changes in standard uncertainty units. Memory, length and failure rules are those of rm_constants_value_batch.
#[unsafe(no_mangle)]
pub extern "C" fn rm_constants_change_in_sigma_batch(c: *const u32, c_len: usize, from_year: *const u16, from_len: usize, to_year: *const u16, to_len: usize, out: *mut f64, out_len: usize, failed: *mut usize, detail: *mut rm_constants_detail) -> i32 {
    if let Err(e) = check_len("from_len", c_len, from_len, detail) { return e; }
    if let Err(e) = check_len("to_len", c_len, to_len, detail) { return e; }
    let c = match input(c, c_len, "c", detail) { Ok(v) => v, Err(e) => return e };
    let from = match input(from_year, from_len, "from_year", detail) { Ok(v) => v, Err(e) => return e };
    let to = match input(to_year, to_len, "to_year", detail) { Ok(v) => v, Err(e) => return e };
    run(c_len, out, out_len, failed, detail, |i, d| {
        constant(c[i], d).and_then(|c| ricemath_constants::change_in_sigma(c, from[i], to[i]).map_err(|e| from_error(d, e)))
    })
}
