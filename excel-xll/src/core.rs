//! The worksheet functions as plain Rust. Each function reads `Arg` values and gives an `Out` or a `Failure`.
//! A `Failure` has the kind (`#VALUE!` or `#NUM!`), the name of the argument and the reason.

use core::ffi::c_char;
use ricemath_constants_capi as c;

/// An argument as the worksheet gave it.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// A number.
    Num(f64),
    /// Text.
    Text(String),
    /// A logical value.
    Bool(bool),
    /// The argument is left out or empty.
    Missing,
    /// Any other type (an error value, an array).
    Other,
}

/// The result of a function.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// A number.
    Num(f64),
    /// A logical value.
    Bool(bool),
    /// Text.
    Text(String),
}

/// The Excel error that the caller sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// `#VALUE!`: the argument has the wrong type or the text is not known.
    Value,
    /// `#NUM!`: the number is not allowed (an unknown constant index or year).
    Num,
}

/// An input that the library rejects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// The Excel error.
    pub kind: ErrorKind,
    /// The name of the argument.
    pub argument: String,
    /// The rule that the input breaks.
    pub reason: String,
}

fn failure(kind: ErrorKind, argument: &str, reason: &str) -> Failure {
    Failure {
        kind,
        argument: argument.to_string(),
        reason: reason.to_string(),
    }
}

/// The documentation of one argument.
#[derive(Debug)]
pub struct ArgDoc {
    /// The name that Excel shows.
    pub name: &'static str,
    /// The help text of the argument.
    pub help: &'static str,
}

/// One registered worksheet function.
#[derive(Debug)]
pub struct Spec {
    /// The name in the worksheet, `RM.CONSTANTS.<NAME>`.
    pub name: &'static str,
    /// The exported symbol of the DLL.
    pub symbol: &'static str,
    /// The C function of the library that this function calls.
    pub c_function: &'static str,
    /// The arguments, in order.
    pub args: &'static [ArgDoc],
    /// The help text of the function.
    pub help: &'static str,
    /// The code.
    pub run: fn(&[Arg]) -> Result<Out, Failure>,
}

fn empty_detail() -> c::rm_constants_detail {
    c::rm_constants_detail {
        kind: 0,
        argument: [0; c::ARGUMENT_SIZE],
        reason: [0; c::REASON_SIZE],
    }
}

fn read_text(field: &[c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .take_while(|b| **b != 0)
        .map(|b| b.to_le_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Turns a status of the C library into a failure. `numeric` is true when the argument is a number.
fn from_status(
    status: i32,
    d: &c::rm_constants_detail,
    numeric: bool,
    argument: Option<&str>,
) -> Failure {
    let kind = if status == c::RM_CONSTANTS_INVALID_INPUT && numeric {
        ErrorKind::Num
    } else {
        ErrorKind::Value
    };
    let named = read_text(&d.argument);
    let name = argument.unwrap_or(&named);
    failure(kind, name, &read_text(&d.reason))
}

fn whole(x: f64, max: f64, name: &str) -> Result<u32, Failure> {
    if !x.is_finite() || x.fract() != 0.0 || x < 0.0 || x > max {
        return Err(failure(
            ErrorKind::Num,
            name,
            "the number is not a whole number in the allowed range",
        ));
    }
    // The range and the whole value are checked above.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Rust has no checked float-to-integer conversion; the preceding finite, whole, and range checks prove this u32 cast is exact"
    )]
    Ok(x as u32)
}

fn wrong_type(name: &str, a: &Arg) -> Failure {
    let reason = if *a == Arg::Missing {
        "the argument is missing"
    } else {
        "the argument has the wrong type"
    };
    failure(ErrorKind::Value, name, reason)
}

fn find_text(t: &str, name: &str) -> Result<u32, Failure> {
    let mut out = 0u32;
    let mut d = empty_detail();
    let s = c::rm_constants_find(t.as_ptr().cast(), t.len(), &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(out)
    } else {
        Err(from_status(s, &d, false, Some(name)))
    }
}

/// The constant argument: a whole number (the index) or a text (key, symbol or name).
fn constant(a: &Arg) -> Result<u32, Failure> {
    match a {
        Arg::Num(x) => whole(*x, f64::from(u32::MAX), "c"),
        Arg::Text(t) => find_text(t, "c"),
        other => Err(wrong_type("c", other)),
    }
}

fn year(a: &Arg, name: &str) -> Result<u16, Failure> {
    match a {
        Arg::Num(x) => whole(*x, 65535.0, name).map(|v| u16::try_from(v).unwrap_or(u16::MAX)),
        other => Err(wrong_type(name, other)),
    }
}

fn text_arg<'a>(a: &'a Arg, name: &str) -> Result<&'a str, Failure> {
    match a {
        Arg::Text(t) => Ok(t),
        other => Err(wrong_type(name, other)),
    }
}

type ByConstantF64 = extern "C" fn(u32, *mut f64, *mut c::rm_constants_detail) -> i32;
type ByConstantText =
    extern "C" fn(u32, *mut c_char, usize, *mut usize, *mut c::rm_constants_detail) -> i32;

fn by_c_f64(a: &[Arg], f: ByConstantF64) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let mut out = 0.0;
    let mut d = empty_detail();
    let s = f(k, &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(out))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn is_exact(a: &[Arg]) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let mut out = 0i32;
    let mut d = empty_detail();
    let s = c::rm_constants_is_exact(k, &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Bool(out != 0))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn by_c_text(a: &[Arg], f: ByConstantText) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let mut needed = 0usize;
    let mut d = empty_detail();
    // First call with no buffer: the library gives the size in `needed`.
    let s = f(k, core::ptr::null_mut(), 0, &raw mut needed, &raw mut d);
    if s != c::RM_CONSTANTS_OK && s != c::RM_CONSTANTS_LENGTH {
        return Err(from_status(s, &d, true, None));
    }
    let mut buf: Vec<c_char> = vec![0; needed];
    let s = f(k, buf.as_mut_ptr(), buf.len(), &raw mut needed, &raw mut d);
    if s != c::RM_CONSTANTS_OK {
        return Err(from_status(s, &d, true, None));
    }
    Ok(Out::Text(read_text(&buf)))
}

fn lookup(
    a: &[Arg],
    f: extern "C" fn(*const c_char, usize, *mut u32, *mut c::rm_constants_detail) -> i32,
) -> Result<Out, Failure> {
    let t = text_arg(a.first().unwrap_or(&Arg::Missing), "text")?;
    let mut out = 0u32;
    let mut d = empty_detail();
    let s = f(t.as_ptr().cast(), t.len(), &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(f64::from(out)))
    } else {
        Err(from_status(s, &d, false, Some("text")))
    }
}

fn codata_year(_: &[Arg]) -> Result<Out, Failure> {
    let mut out = 0u16;
    let mut d = empty_detail();
    let s = c::rm_constants_codata_year(&raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(f64::from(out)))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn value_in(a: &[Arg]) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let y = year(a.get(1).unwrap_or(&Arg::Missing), "year")?;
    let mut out = 0.0;
    let mut d = empty_detail();
    let s = c::rm_constants_value_in(k, y, &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(out))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn is_exact_in(a: &[Arg]) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let y = year(a.get(1).unwrap_or(&Arg::Missing), "year")?;
    let mut out = 0i32;
    let mut d = empty_detail();
    let s = c::rm_constants_is_exact_in(k, y, &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Bool(out != 0))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn change_in_sigma(a: &[Arg]) -> Result<Out, Failure> {
    let k = constant(a.first().unwrap_or(&Arg::Missing))?;
    let from = year(a.get(1).unwrap_or(&Arg::Missing), "from_year")?;
    let to = year(a.get(2).unwrap_or(&Arg::Missing), "to_year")?;
    let mut out = 0.0;
    let mut d = empty_detail();
    let s = c::rm_constants_change_in_sigma(k, from, to, &raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(out))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

fn named(f: extern "C" fn(*mut f64, *mut c::rm_constants_detail) -> i32) -> Result<Out, Failure> {
    let mut out = 0.0;
    let mut d = empty_detail();
    let s = f(&raw mut out, &raw mut d);
    if s == c::RM_CONSTANTS_OK {
        Ok(Out::Num(out))
    } else {
        Err(from_status(s, &d, true, None))
    }
}

const C_ARG: &[ArgDoc] = &[ArgDoc {
    name: "c",
    help: "The constant: its index (a whole number) or its key, symbol or name as text.",
}];
const C_YEAR_ARGS: &[ArgDoc] = &[
    ArgDoc {
        name: "c",
        help: "The constant: its index (a whole number) or its key, symbol or name as text.",
    },
    ArgDoc {
        name: "year",
        help: "The year of the CODATA adjustment: 2010, 2014 or 2022.",
    },
];
const TEXT_ARG: &[ArgDoc] = &[ArgDoc {
    name: "text",
    help: "The text to find.",
}];

macro_rules! by_c {
    ($sym:literal, $name:literal, $cf:ident, $runner:ident, $help:literal) => {
        Spec {
            name: concat!("RM.CONSTANTS.", $name),
            symbol: $sym,
            c_function: stringify!($cf),
            args: C_ARG,
            help: $help,
            run: |a| $runner(a, c::$cf),
        }
    };
}

macro_rules! getter {
    ($f:ident, $cf:ident, $name:literal, $help:literal) => {
        Spec {
            name: concat!("RM.CONSTANTS.", $name),
            symbol: concat!("rm_xll_", stringify!($f)),
            c_function: stringify!($cf),
            args: &[],
            help: $help,
            run: |_| named(c::$cf),
        }
    };
}

/// All registered functions, in the order of registration.
pub static FUNCTIONS: &[Spec] = &[
    by_c!(
        "rm_xll_value",
        "VALUE",
        rm_constants_value,
        by_c_f64,
        "The recommended value of a constant, in the unit that UNIT gives."
    ),
    by_c!(
        "rm_xll_uncertainty",
        "UNCERTAINTY",
        rm_constants_uncertainty,
        by_c_f64,
        "The standard uncertainty of a constant, in its unit. It is 0 for an exact constant."
    ),
    by_c!(
        "rm_xll_relative_uncertainty",
        "RELATIVE_UNCERTAINTY",
        rm_constants_relative_uncertainty,
        by_c_f64,
        "The standard uncertainty divided by the absolute value. It has no unit and is 0 for an exact constant."
    ),
    Spec {
        name: "RM.CONSTANTS.IS_EXACT",
        symbol: "rm_xll_is_exact",
        c_function: "rm_constants_is_exact",
        args: C_ARG,
        help: "TRUE when the constant is exact, FALSE when it has an uncertainty.",
        run: is_exact,
    },
    by_c!(
        "rm_xll_unit",
        "UNIT",
        rm_constants_unit,
        by_c_text,
        "The unit of a constant as text, for example m s-1. A number with no unit gives 1."
    ),
    by_c!(
        "rm_xll_name",
        "NAME",
        rm_constants_name,
        by_c_text,
        "The name of a constant in plain words."
    ),
    by_c!(
        "rm_xll_key",
        "KEY",
        rm_constants_key,
        by_c_text,
        "The key of a constant in snake case."
    ),
    Spec {
        name: "RM.CONSTANTS.FIND",
        symbol: "rm_xll_find",
        c_function: "rm_constants_find",
        args: TEXT_ARG,
        help: "The index of the constant that the key, symbol or name matches (case does not matter).",
        run: |a| lookup(a, c::rm_constants_find),
    },
    Spec {
        name: "RM.CONSTANTS.FROM_KEY",
        symbol: "rm_xll_from_key",
        c_function: "rm_constants_from_key",
        args: TEXT_ARG,
        help: "The index of the constant with this exact key (case matters).",
        run: |a| lookup(a, c::rm_constants_from_key),
    },
    Spec {
        name: "RM.CONSTANTS.CODATA_YEAR",
        symbol: "rm_xll_codata_year",
        c_function: "rm_constants_codata_year",
        args: &[],
        help: "The year of the CODATA adjustment of the main table.",
        run: codata_year,
    },
    Spec {
        name: "RM.CONSTANTS.VALUE_IN",
        symbol: "rm_xll_value_in",
        c_function: "rm_constants_value_in",
        args: C_YEAR_ARGS,
        help: "The value of a constant in the CODATA adjustment of a year.",
        run: value_in,
    },
    Spec {
        name: "RM.CONSTANTS.IS_EXACT_IN",
        symbol: "rm_xll_is_exact_in",
        c_function: "rm_constants_is_exact_in",
        args: C_YEAR_ARGS,
        help: "TRUE when the constant is exact in the CODATA adjustment of a year.",
        run: is_exact_in,
    },
    Spec {
        name: "RM.CONSTANTS.CHANGE_IN_SIGMA",
        symbol: "rm_xll_change_in_sigma",
        c_function: "rm_constants_change_in_sigma",
        args: &[
            ArgDoc {
                name: "c",
                help: "The constant: its index (a whole number) or its key, symbol or name as text.",
            },
            ArgDoc {
                name: "from_year",
                help: "The year of the earlier adjustment.",
            },
            ArgDoc {
                name: "to_year",
                help: "The year of the adjustment to compare.",
            },
        ],
        help: "The change of a constant between two adjustments, in units of the earlier standard uncertainty.",
        run: change_in_sigma,
    },
    getter!(
        speed_of_light,
        rm_constants_speed_of_light,
        "SPEED_OF_LIGHT",
        "The speed of light in vacuum, in m s-1."
    ),
    getter!(
        planck,
        rm_constants_planck,
        "PLANCK",
        "The Planck constant, in J Hz-1."
    ),
    getter!(
        reduced_planck,
        rm_constants_reduced_planck,
        "REDUCED_PLANCK",
        "The reduced Planck constant (h-bar), in J s."
    ),
    getter!(
        elementary_charge,
        rm_constants_elementary_charge,
        "ELEMENTARY_CHARGE",
        "The elementary charge, in C."
    ),
    getter!(
        boltzmann,
        rm_constants_boltzmann,
        "BOLTZMANN",
        "The Boltzmann constant, in J K-1."
    ),
    getter!(
        avogadro,
        rm_constants_avogadro,
        "AVOGADRO",
        "The Avogadro constant, in mol-1."
    ),
    getter!(
        gas_constant,
        rm_constants_gas_constant,
        "GAS_CONSTANT",
        "The molar gas constant, in J mol-1 K-1."
    ),
    getter!(
        gravitation,
        rm_constants_gravitation,
        "GRAVITATION",
        "The Newtonian constant of gravitation, in m3 kg-1 s-2."
    ),
    getter!(
        electron_mass,
        rm_constants_electron_mass,
        "ELECTRON_MASS",
        "The mass of the electron, in kg."
    ),
    getter!(
        proton_mass,
        rm_constants_proton_mass,
        "PROTON_MASS",
        "The mass of the proton, in kg."
    ),
    getter!(
        neutron_mass,
        rm_constants_neutron_mass,
        "NEUTRON_MASS",
        "The mass of the neutron, in kg."
    ),
    getter!(
        atomic_mass_constant,
        rm_constants_atomic_mass_constant,
        "ATOMIC_MASS_CONSTANT",
        "The atomic mass constant, in kg."
    ),
    getter!(
        fine_structure,
        rm_constants_fine_structure,
        "FINE_STRUCTURE",
        "The fine-structure constant. It has no unit (1)."
    ),
    getter!(
        vacuum_permittivity,
        rm_constants_vacuum_permittivity,
        "VACUUM_PERMITTIVITY",
        "The vacuum electric permittivity, in F m-1."
    ),
    getter!(
        vacuum_permeability,
        rm_constants_vacuum_permeability,
        "VACUUM_PERMEABILITY",
        "The vacuum magnetic permeability, in N A-2."
    ),
    getter!(
        stefan_boltzmann,
        rm_constants_stefan_boltzmann,
        "STEFAN_BOLTZMANN",
        "The Stefan-Boltzmann constant, in W m-2 K-4."
    ),
    getter!(
        rydberg,
        rm_constants_rydberg,
        "RYDBERG",
        "The Rydberg constant, in m-1."
    ),
    getter!(
        bohr_radius,
        rm_constants_bohr_radius,
        "BOHR_RADIUS",
        "The Bohr radius, in m."
    ),
    getter!(
        bohr_magneton,
        rm_constants_bohr_magneton,
        "BOHR_MAGNETON",
        "The Bohr magneton, in J T-1."
    ),
    getter!(
        faraday,
        rm_constants_faraday,
        "FARADAY",
        "The Faraday constant, in C mol-1."
    ),
];
