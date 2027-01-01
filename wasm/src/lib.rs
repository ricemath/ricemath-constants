//! WebAssembly boundary of `ricemath-constants`, for the npm package `@ricemath/constants`.
//!
//! Each public function of the Rust crate is exported as `rm_<name>`. The exports use only numbers.
//! Text goes through two fixed buffers of this module (`rm_input_ptr`, `rm_output_ptr`), so no call
//! allocates and nothing stays in memory after a call. A failed call returns NaN or -1; `rm_status`
//! gives the kind, and the output buffer holds the argument name and the reason.
//! The status of the last call is in `rm_status`. The module is for one thread.
//!
//! The ES module in `wasm/js/` wraps these exports; do not call them from other code.
#![deny(unsafe_code)]
#![expect(
    clippy::cast_possible_truncation,
    reason = "the wasm32 ABI represents buffer addresses as u32 even when host tests use wider pointers"
)]

use core::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};
use ricemath_constants as rm;
use ricemath_constants::Constant;

/// Size of the input buffer in bytes.
pub const INPUT_CAP: usize = 256;
/// Size of the output buffer in bytes.
pub const OUTPUT_CAP: usize = 2048;

/// Status: success.
pub const OK: u32 = 0;
/// Status: an input is not valid.
pub const INVALID_INPUT: u32 = 1;
/// Status: the text is longer than the input buffer.
pub const LENGTH: u32 = 2;
/// Status: an internal fault.
pub const INTERNAL: u32 = 5;

static INPUT: [AtomicU8; INPUT_CAP] = [const { AtomicU8::new(0) }; INPUT_CAP];
static OUTPUT: [AtomicU8; OUTPUT_CAP] = [const { AtomicU8::new(0) }; OUTPUT_CAP];
static STATUS: AtomicU32 = AtomicU32::new(0);
static ARGUMENT_LEN: AtomicU32 = AtomicU32::new(0);
static REASON_LEN: AtomicU32 = AtomicU32::new(0);

fn put(offset: usize, bytes: &[u8]) -> usize {
    let mut n = 0;
    for (cell, b) in OUTPUT.iter().skip(offset).zip(bytes) {
        cell.store(*b, Relaxed);
        n += 1;
    }
    n
}

fn put_f64(offset: usize, v: f64) {
    put(offset, &v.to_le_bytes());
}

fn put_u32(offset: usize, v: u32) {
    put(offset, &v.to_le_bytes());
}

/// Starts a call: the status is success until a failure says otherwise.
fn begin() {
    STATUS.store(OK, Relaxed);
    ARGUMENT_LEN.store(0, Relaxed);
    REASON_LEN.store(0, Relaxed);
}

fn fail(kind: u32, argument: &str, reason: &str) {
    let a = put(0, argument.as_bytes());
    let r = put(a, reason.as_bytes());
    STATUS.store(kind, Relaxed);
    ARGUMENT_LEN.store(u32::try_from(a).unwrap_or(0), Relaxed);
    REASON_LEN.store(u32::try_from(r).unwrap_or(0), Relaxed);
}

fn constant(c: u32) -> Option<Constant> {
    let k = Constant::ALL.get(c as usize).copied();
    if k.is_none() {
        fail(
            INVALID_INPUT,
            "c",
            "the constant index is not below the count of `list`",
        );
    }
    k
}

fn year(argument: &str, y: u32) -> Option<u16> {
    let v = u16::try_from(y).ok();
    if v.is_none() {
        fail(
            INVALID_INPUT,
            argument,
            "the year is not a whole number from 0 to 65535",
        );
    }
    v
}

fn from_error(e: rm::Error) {
    match e {
        rm::Error::NotFinite { input } => {
            fail(INVALID_INPUT, input, "the argument is NaN or infinite");
        }
        rm::Error::OutOfRange { input, rule } => fail(INVALID_INPUT, input, rule),
        _ => fail(
            INTERNAL,
            "",
            "an error that the WebAssembly module does not know",
        ),
    }
}

fn lookup_error(e: &rm::LookupError<'_>) {
    match e {
        rm::LookupError::NotFound { .. } => fail(
            INVALID_INPUT,
            "text",
            "no constant has this key, symbol or name",
        ),
        rm::LookupError::Ambiguous { .. } => fail(
            INVALID_INPUT,
            "text",
            "the text is a symbol of two constants",
        ),
        _ => fail(
            INTERNAL,
            "text",
            "an error that the WebAssembly module does not know",
        ),
    }
}

/// Reads `len` bytes of the input buffer as text and gives it to `f`.
fn with_text<R>(len: u32, f: impl FnOnce(&str) -> R) -> Option<R> {
    let len = len as usize;
    if len > INPUT_CAP {
        fail(LENGTH, "text", "the text is longer than 256 bytes");
        return None;
    }
    let mut buf = [0u8; INPUT_CAP];
    for (b, cell) in buf.iter_mut().zip(INPUT.iter()).take(len) {
        *b = cell.load(Relaxed);
    }
    if let Ok(t) = core::str::from_utf8(buf.get(..len).unwrap_or(&[])) {
        Some(f(t))
    } else {
        fail(INVALID_INPUT, "text", "the text is not valid UTF-8");
        None
    }
}

/// The exports. `unsafe` appears only in the `no_mangle` attributes; there is no `unsafe` block.
#[expect(
    unsafe_code,
    reason = "the WebAssembly loader requires unmangled export names, which Rust marks as unsafe attributes"
)]
mod exports {
    use super::{
        ARGUMENT_LEN, Constant, INPUT, INPUT_CAP, OUTPUT, OUTPUT_CAP, REASON_LEN, Relaxed, STATUS,
        begin, constant, from_error, lookup_error, put, put_f64, put_u32, rm, with_text, year,
    };

    /// Address of the input buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_input_ptr() -> u32 {
        INPUT.as_ptr() as usize as u32
    }

    /// Address of the output buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_output_ptr() -> u32 {
        OUTPUT.as_ptr() as usize as u32
    }

    /// Size of the input buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_input_cap() -> u32 {
        INPUT_CAP as u32
    }

    /// Size of the output buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_output_cap() -> u32 {
        OUTPUT_CAP as u32
    }

    /// Status of the last call: 0 is success.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_status() -> u32 {
        STATUS.load(Relaxed)
    }

    /// Length of the argument name of the last error, at the start of the output buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_error_argument_len() -> u32 {
        ARGUMENT_LEN.load(Relaxed)
    }

    /// Length of the reason of the last error, right after the argument name.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_error_reason_len() -> u32 {
        REASON_LEN.load(Relaxed)
    }

    macro_rules! by_constant_f64 {
        ($name:ident, $f:path) => {
            #[doc = concat!("WebAssembly export `", stringify!($name), "`.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $name(c: u32) -> f64 {
                begin();
                constant(c).map_or(f64::NAN, $f)
            }
        };
    }
    by_constant_f64!(rm_value, rm::value);
    by_constant_f64!(rm_uncertainty, rm::uncertainty);
    by_constant_f64!(rm_relative_uncertainty, rm::relative_uncertainty);

    /// 1 when the constant is exact, else 0; -1 on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_is_exact(c: u32) -> i32 {
        begin();
        constant(c).map_or(-1, |k| i32::from(rm::is_exact(k)))
    }

    /// The value; the standard uncertainty goes to the first 8 bytes of the output buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_measured(c: u32) -> f64 {
        begin();
        constant(c).map_or(f64::NAN, |k| {
            let m = rm::measured(k);
            put_f64(0, m.std_dev());
            m.value()
        })
    }

    macro_rules! by_constant_text {
        ($name:ident, $f:path) => {
            #[doc = concat!("WebAssembly export `", stringify!($name), "`.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $name(c: u32) -> i32 {
                begin();
                constant(c).map_or(-1, |k| {
                    i32::try_from(put(0, $f(k).as_bytes())).unwrap_or(-1)
                })
            }
        };
    }
    by_constant_text!(rm_unit, rm::unit);
    by_constant_text!(rm_name, rm::name);
    by_constant_text!(rm_key, rm::key);

    /// Index of the constant that the text in the input buffer names; -1 on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_find(len: u32) -> i32 {
        begin();
        with_text(len, |t| match rm::find(t) {
            Ok(k) => k as i32,
            Err(e) => {
                lookup_error(&e);
                -1
            }
        })
        .unwrap_or(-1)
    }

    /// Index of the constant with this exact key; -1 on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_from_key(len: u32) -> i32 {
        begin();
        with_text(len, |t| match rm::from_key(t) {
            Ok(k) => k as i32,
            Err(e) => {
                lookup_error(&e);
                -1
            }
        })
        .unwrap_or(-1)
    }

    /// Writes the matching indexes as little-endian u32 to the output buffer; gives their count, or -1.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_search(len: u32) -> i32 {
        begin();
        with_text(len, |t| {
            let mut found = [Constant::SpeedOfLight; Constant::ALL.len()];
            let n = rm::search(t, &mut found);
            for (i, k) in found.iter().take(n).enumerate() {
                put_u32(i * 4, *k as u32);
            }
            i32::try_from(n).unwrap_or(-1)
        })
        .unwrap_or(-1)
    }

    /// Writes the indexes of all constants as little-endian u32; gives their count.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_list() -> i32 {
        begin();
        let mut n = 0;
        for (i, k) in rm::list().enumerate() {
            put_u32(i * 4, k as u32);
            n += 1;
        }
        n
    }

    /// The year of the CODATA adjustment of the main table.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_codata_year() -> u32 {
        begin();
        u32::from(rm::codata_year())
    }

    /// Writes the years as little-endian u32; gives their count.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_years() -> i32 {
        begin();
        let ys = rm::years();
        for (i, y) in ys.iter().enumerate() {
            put_u32(i * 4, u32::from(*y));
        }
        i32::try_from(ys.len()).unwrap_or(-1)
    }

    /// The value in the adjustment of `year`; NaN on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_value_in(c: u32, y: u32) -> f64 {
        begin();
        let (Some(k), Some(y)) = (constant(c), year("year", y)) else {
            return f64::NAN;
        };
        rm::value_in(k, y).unwrap_or_else(|e| {
            from_error(e);
            f64::NAN
        })
    }

    /// The value in the adjustment of `year`; the standard uncertainty goes to the output buffer.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_measured_in(c: u32, y: u32) -> f64 {
        begin();
        let (Some(k), Some(y)) = (constant(c), year("year", y)) else {
            return f64::NAN;
        };
        match rm::measured_in(k, y) {
            Ok(m) => {
                put_f64(0, m.std_dev());
                m.value()
            }
            Err(e) => {
                from_error(e);
                f64::NAN
            }
        }
    }

    /// 1 when the constant is exact in the adjustment of `year`, else 0; -1 on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_is_exact_in(c: u32, y: u32) -> i32 {
        begin();
        let (Some(k), Some(y)) = (constant(c), year("year", y)) else {
            return -1;
        };
        rm::is_exact_in(k, y).map_or_else(
            |e| {
                from_error(e);
                -1
            },
            i32::from,
        )
    }

    /// The change between two adjustments in units of the earlier standard uncertainty; NaN on error.
    #[unsafe(no_mangle)]
    pub extern "C" fn rm_change_in_sigma(c: u32, from_year: u32, to_year: u32) -> f64 {
        begin();
        let Some(k) = constant(c) else {
            return f64::NAN;
        };
        let (Some(a), Some(b)) = (year("from_year", from_year), year("to_year", to_year)) else {
            return f64::NAN;
        };
        rm::change_in_sigma(k, a, b).unwrap_or_else(|e| {
            from_error(e);
            f64::NAN
        })
    }

    // Each row is three little-endian u32 words in INPUT. Results start at byte
    // 256 in OUTPUT, leaving room for the first error's argument and reason.
    fn batch_rows(n: u32, scalar: impl Fn(u32, u32, u32) -> f64) -> i32 {
        begin();
        if n > 16 {
            super::fail(super::LENGTH, "c", "a batch chunk exceeds 16 rows");
            return -2;
        }
        let mut first = -1;
        let mut detail = [0; 256];
        let mut status = 0;
        let mut argument_len = 0;
        let mut reason_len = 0;
        for row in 0..n as usize {
            let mut words = [0; 3];
            for (column, word) in words.iter_mut().enumerate() {
                let mut bytes = [0; 4];
                for (byte, cell) in bytes
                    .iter_mut()
                    .zip(INPUT.iter().skip(row * 12 + column * 4))
                {
                    *byte = cell.load(Relaxed);
                }
                *word = u32::from_le_bytes(bytes);
            }
            let [c, from, to] = words;
            let value = scalar(c, from, to);
            if STATUS.load(Relaxed) != super::OK && first == -1 {
                first = i32::try_from(row).unwrap_or(-2);
                status = STATUS.load(Relaxed);
                argument_len = ARGUMENT_LEN.load(Relaxed);
                reason_len = REASON_LEN.load(Relaxed);
                for (byte, cell) in detail.iter_mut().zip(OUTPUT.iter()) {
                    *byte = cell.load(Relaxed);
                }
            }
            put_f64(256 + row * 8, value);
        }
        begin();
        if first >= 0 {
            put(0, &detail);
            STATUS.store(status, Relaxed);
            ARGUMENT_LEN.store(argument_len, Relaxed);
            REASON_LEN.store(reason_len, Relaxed);
        }
        first
    }

    macro_rules! batch_export {
        ($name:ident, $scalar:expr) => {
            #[doc = concat!("Evaluate up to 16 rows through `", stringify!($name), "`; return the first failed index or -1.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $name(n: u32) -> i32 {
                batch_rows(n, $scalar)
            }
        };
    }
    batch_export!(rm_value_batch, |c, _, _| rm_value(c));
    batch_export!(rm_uncertainty_batch, |c, _, _| rm_uncertainty(c));
    batch_export!(rm_relative_uncertainty_batch, |c, _, _| {
        rm_relative_uncertainty(c)
    });
    batch_export!(rm_value_in_batch, |c, year, _| rm_value_in(c, year));
    batch_export!(rm_change_in_sigma_batch, |c, a, b| rm_change_in_sigma(
        c, a, b
    ));

    macro_rules! named {
        ($plain:ident, $with:ident, $f:ident, $fu:ident) => {
            #[doc = concat!("WebAssembly export `", stringify!($plain), "`.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $plain() -> f64 {
                begin();
                rm::$f()
            }
            /// The value; the standard uncertainty goes to the output buffer.
            #[doc = concat!("WebAssembly export `", stringify!($with), "`.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $with() -> f64 {
                begin();
                let m = rm::$fu();
                put_f64(0, m.std_dev());
                m.value()
            }
        };
    }
    named!(
        rm_speed_of_light,
        rm_speed_of_light_u,
        speed_of_light,
        speed_of_light_u
    );
    named!(rm_planck, rm_planck_u, planck, planck_u);
    named!(
        rm_reduced_planck,
        rm_reduced_planck_u,
        reduced_planck,
        reduced_planck_u
    );
    named!(
        rm_elementary_charge,
        rm_elementary_charge_u,
        elementary_charge,
        elementary_charge_u
    );
    named!(rm_boltzmann, rm_boltzmann_u, boltzmann, boltzmann_u);
    named!(rm_avogadro, rm_avogadro_u, avogadro, avogadro_u);
    named!(
        rm_gas_constant,
        rm_gas_constant_u,
        gas_constant,
        gas_constant_u
    );
    named!(rm_gravitation, rm_gravitation_u, gravitation, gravitation_u);
    named!(
        rm_electron_mass,
        rm_electron_mass_u,
        electron_mass,
        electron_mass_u
    );
    named!(rm_proton_mass, rm_proton_mass_u, proton_mass, proton_mass_u);
    named!(
        rm_neutron_mass,
        rm_neutron_mass_u,
        neutron_mass,
        neutron_mass_u
    );
    named!(
        rm_atomic_mass_constant,
        rm_atomic_mass_constant_u,
        atomic_mass_constant,
        atomic_mass_constant_u
    );
    named!(
        rm_fine_structure,
        rm_fine_structure_u,
        fine_structure,
        fine_structure_u
    );
    named!(
        rm_vacuum_permittivity,
        rm_vacuum_permittivity_u,
        vacuum_permittivity,
        vacuum_permittivity_u
    );
    named!(
        rm_vacuum_permeability,
        rm_vacuum_permeability_u,
        vacuum_permeability,
        vacuum_permeability_u
    );
    named!(
        rm_stefan_boltzmann,
        rm_stefan_boltzmann_u,
        stefan_boltzmann,
        stefan_boltzmann_u
    );
    named!(rm_rydberg, rm_rydberg_u, rydberg, rydberg_u);
    named!(rm_bohr_radius, rm_bohr_radius_u, bohr_radius, bohr_radius_u);
    named!(
        rm_bohr_magneton,
        rm_bohr_magneton_u,
        bohr_magneton,
        bohr_magneton_u
    );
    named!(rm_faraday, rm_faraday_u, faraday, faraday_u);
}

pub use exports::*;
