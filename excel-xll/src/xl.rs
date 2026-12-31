//! The Excel boundary: XLOPER12 structs, the exports that Excel calls, and the registration.
//!
//! Written from the public documentation of the add-in interface (structure layout, type codes, the
//! `xlAutoOpen`, `xlAutoFree12` and `xlfRegister` calls). Excel passes and takes pointers, so the code
//! here is `unsafe`; each block has a `// SAFETY:` comment. No panic leaves an export.
#![expect(
    clippy::not_unsafe_ptr_arg_deref,
    reason = "Excel requires safe C exports that dereference the host-owned XLOPER12 pointers"
)]

use crate::core::{Arg, ErrorKind, FUNCTIONS, Failure, Out, Spec};
use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

/// Type code: number.
pub const XLTYPE_NUM: u32 = 0x0001;
/// Type code: text.
pub const XLTYPE_STR: u32 = 0x0002;
/// Type code: logical value.
pub const XLTYPE_BOOL: u32 = 0x0004;
/// Type code: error value.
pub const XLTYPE_ERR: u32 = 0x0010;
/// Type code: argument left out.
pub const XLTYPE_MISSING: u32 = 0x0080;
/// Type code: empty cell.
pub const XLTYPE_NIL: u32 = 0x0100;
/// Type code: 32-bit integer.
pub const XLTYPE_INT: u32 = 0x0800;
/// Flag: Excel calls `xlAutoFree12` when it has read the result.
pub const XLBIT_DLL_FREE: u32 = 0x4000;
/// Flag: the value belongs to Excel (`xlFree` releases it).
pub const XLBIT_XL_FREE: u32 = 0x1000;
/// Error code of `#VALUE!`.
pub const XLERR_VALUE: i32 = 15;
/// Error code of `#NUM!`.
pub const XLERR_NUM: i32 = 36;
/// The longest text of a cell, in UTF-16 units.
pub const MAX_TEXT: usize = 32767;

/// The value part of an XLOPER12 (16 bytes; only the fields that this add-in uses are named).
#[repr(C)]
#[derive(Clone, Copy)]
pub union XlValue {
    /// A number.
    pub num: f64,
    /// Text: a pointer to a length (UTF-16 unit) followed by the units.
    pub str_: *mut u16,
    /// A logical value or a 32-bit integer.
    pub w: i32,
    /// An error code.
    pub err: i32,
    /// Fills the union to the size of the largest field of the Excel structure.
    pub reserve: [u64; 2],
}

impl core::fmt::Debug for XlValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("XlValue").finish_non_exhaustive()
    }
}

/// The XLOPER12 structure of the add-in interface.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Xloper12 {
    /// The value.
    pub val: XlValue,
    /// The type code and flags.
    pub xltype: u32,
}

impl Xloper12 {
    /// An XLOPER12 of the type `xltype` with an empty value.
    #[must_use]
    pub const fn empty(xltype: u32) -> Self {
        Self {
            val: XlValue { reserve: [0; 2] },
            xltype,
        }
    }
}

/// Reads an argument. A null pointer is an argument that is left out.
#[must_use]
pub fn read_arg(p: *const Xloper12) -> Arg {
    if p.is_null() {
        return Arg::Missing;
    }
    // SAFETY: Excel (or the test) passes a pointer to a valid XLOPER12 for each argument.
    let x = unsafe { &*p };
    match x.xltype & 0x0FFF {
        // SAFETY: the numeric type tag identifies the initialized union field.
        XLTYPE_NUM => Arg::Num(unsafe { x.val.num }),
        // SAFETY: the integer type tag identifies the initialized union field.
        XLTYPE_INT => Arg::Num(f64::from(unsafe { x.val.w })),
        // SAFETY: the logical type tag identifies the initialized union field.
        XLTYPE_BOOL => Arg::Bool(unsafe { x.val.w } != 0),
        XLTYPE_MISSING | XLTYPE_NIL => Arg::Missing,
        XLTYPE_STR => {
            // SAFETY: the text type tag identifies the initialized union field.
            let s = unsafe { x.val.str_ };
            if s.is_null() {
                return Arg::Other;
            }
            // SAFETY: Excel text starts with its initialized UTF-16 length.
            let n = usize::from(unsafe { *s });
            // SAFETY: Excel stores the text units immediately after the length.
            let start = unsafe { s.add(1) };
            // SAFETY: Excel owns the following n initialized UTF-16 units for this call.
            let units = unsafe { core::slice::from_raw_parts(start, n) };
            String::from_utf16(units).map_or(Arg::Other, Arg::Text)
        }
        _ => Arg::Other,
    }
}

fn text_units(s: &str) -> Box<[u16]> {
    let units: Vec<u16> = s.encode_utf16().take(MAX_TEXT).collect();
    let mut buf = Vec::with_capacity(units.len() + 1);
    // The length is at most 32767.
    buf.push(u16::try_from(units.len()).unwrap_or(0));
    buf.extend(units);
    buf.into_boxed_slice()
}

fn boxed(xltype: u32, val: XlValue) -> *mut Xloper12 {
    Box::into_raw(Box::new(Xloper12 {
        val,
        xltype: xltype | XLBIT_DLL_FREE,
    }))
}

/// Builds the result for Excel. Excel gives it back to `xlAutoFree12`.
#[must_use]
pub fn reply(r: Result<Out, Failure>) -> *mut Xloper12 {
    match r {
        Ok(Out::Num(x)) => boxed(XLTYPE_NUM, XlValue { num: x }),
        Ok(Out::Bool(b)) => boxed(XLTYPE_BOOL, XlValue { w: i32::from(b) }),
        Ok(Out::Text(t)) => {
            let p = Box::into_raw(text_units(&t)).cast::<u16>();
            boxed(XLTYPE_STR, XlValue { str_: p })
        }
        Err(f) => error(f.kind),
    }
}

fn error(kind: ErrorKind) -> *mut Xloper12 {
    let err = match kind {
        ErrorKind::Value => XLERR_VALUE,
        ErrorKind::Num => XLERR_NUM,
    };
    boxed(XLTYPE_ERR, XlValue { err })
}

/// Runs the function of a symbol on the arguments. A panic gives `#VALUE!`.
fn invoke(symbol: &str, args: &[*const Xloper12]) -> *mut Xloper12 {
    let run = catch_unwind(AssertUnwindSafe(|| {
        let spec = FUNCTIONS.iter().find(|s| s.symbol == symbol)?;
        let a: Vec<Arg> = args.iter().map(|p| read_arg(*p)).collect();
        Some((spec.run)(&a))
    }));
    match run {
        Ok(Some(r)) => reply(r),
        _ => error(ErrorKind::Value),
    }
}

/// An exported worksheet function, by number of arguments.
#[derive(Clone, Copy, Debug)]
pub enum Export {
    /// No argument.
    A0(extern "system" fn() -> *mut Xloper12),
    /// One argument.
    A1(extern "system" fn(*const Xloper12) -> *mut Xloper12),
    /// Two arguments.
    A2(extern "system" fn(*const Xloper12, *const Xloper12) -> *mut Xloper12),
    /// Three arguments.
    A3(extern "system" fn(*const Xloper12, *const Xloper12, *const Xloper12) -> *mut Xloper12),
}

macro_rules! export_fn {
    ($s:ident, 0) => {
        #[doc = concat!("Excel worksheet export `", stringify!($s), "`.")]
        #[unsafe(no_mangle)]
        pub extern "system" fn $s() -> *mut Xloper12 {
            invoke(stringify!($s), &[])
        }
    };
    ($s:ident, 1) => {
        #[doc = concat!("Excel worksheet export `", stringify!($s), "`.")]
        #[unsafe(no_mangle)]
        pub extern "system" fn $s(a: *const Xloper12) -> *mut Xloper12 {
            invoke(stringify!($s), &[a])
        }
    };
    ($s:ident, 2) => {
        #[doc = concat!("Excel worksheet export `", stringify!($s), "`.")]
        #[unsafe(no_mangle)]
        pub extern "system" fn $s(a: *const Xloper12, b: *const Xloper12) -> *mut Xloper12 {
            invoke(stringify!($s), &[a, b])
        }
    };
    ($s:ident, 3) => {
        #[doc = concat!("Excel worksheet export `", stringify!($s), "`.")]
        #[unsafe(no_mangle)]
        pub extern "system" fn $s(
            a: *const Xloper12,
            b: *const Xloper12,
            c: *const Xloper12,
        ) -> *mut Xloper12 {
            invoke(stringify!($s), &[a, b, c])
        }
    };
}

macro_rules! export_entry {
    ($s:ident, 0) => {
        Export::A0($s)
    };
    ($s:ident, 1) => {
        Export::A1($s)
    };
    ($s:ident, 2) => {
        Export::A2($s)
    };
    ($s:ident, 3) => {
        Export::A3($s)
    };
}

macro_rules! exports {
    ($($s:ident: $n:tt),+ $(,)?) => {
        $( export_fn!($s, $n); )+
        /// Each exported worksheet function with its symbol.
        pub static EXPORTS: &[(&str, Export)] = &[ $( (stringify!($s), export_entry!($s, $n)) ),+ ];
    };
}

exports! {
    rm_xll_value: 1, rm_xll_uncertainty: 1, rm_xll_relative_uncertainty: 1, rm_xll_is_exact: 1,
    rm_xll_unit: 1, rm_xll_name: 1, rm_xll_key: 1, rm_xll_find: 1, rm_xll_from_key: 1,
    rm_xll_codata_year: 0, rm_xll_value_in: 2, rm_xll_is_exact_in: 2, rm_xll_change_in_sigma: 3,
    rm_xll_speed_of_light: 0, rm_xll_planck: 0, rm_xll_reduced_planck: 0, rm_xll_elementary_charge: 0,
    rm_xll_boltzmann: 0, rm_xll_avogadro: 0, rm_xll_gas_constant: 0, rm_xll_gravitation: 0,
    rm_xll_electron_mass: 0, rm_xll_proton_mass: 0, rm_xll_neutron_mass: 0,
    rm_xll_atomic_mass_constant: 0, rm_xll_fine_structure: 0, rm_xll_vacuum_permittivity: 0,
    rm_xll_vacuum_permeability: 0, rm_xll_stefan_boltzmann: 0, rm_xll_rydberg: 0,
    rm_xll_bohr_radius: 0, rm_xll_bohr_magneton: 0, rm_xll_faraday: 0,
}

/// Excel calls this when it has read a result that has the flag `xlbitDLLFree`.
#[unsafe(no_mangle)]
pub extern "system" fn xlAutoFree12(p: *mut Xloper12) {
    if p.is_null() {
        return;
    }
    // SAFETY: `p` came from `reply`, which made it with `Box::into_raw`; Excel gives it back once.
    let x = unsafe { Box::from_raw(p) };
    if x.xltype & 0x0FFF == XLTYPE_STR {
        // SAFETY: the type tag identifies the initialized text pointer field.
        let s = unsafe { x.val.str_ };
        if !s.is_null() {
            // SAFETY: text_units stored the length in the first initialized unit.
            let n = usize::from(unsafe { *s }) + 1;
            // SAFETY: text_units allocated exactly n units and Excel returns them once.
            drop(unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(s, n)) });
        }
    }
}

/// The name that the add-in manager shows. Excel calls it with 1 to get the name.
#[unsafe(no_mangle)]
pub extern "system" fn xlAddInManagerInfo12(action: *const Xloper12) -> *mut Xloper12 {
    match read_arg(action) {
        Arg::Num(1.0) => reply(Ok(Out::Text("RM Constants (CODATA)".to_string()))),
        _ => error(ErrorKind::Value),
    }
}

/// Excel calls this when it loads the add-in. It registers each function. It gives 1 on success.
#[unsafe(no_mangle)]
pub extern "system" fn xlAutoOpen() -> i32 {
    catch_unwind(register_all).unwrap_or(0)
}

/// Excel calls this when it unloads the add-in.
#[unsafe(no_mangle)]
pub extern "system" fn xlAutoClose() -> i32 {
    1
}

/// The category that the function wizard shows.
pub const CATEGORY: &str = "RM Constants";

/// The text arguments of the registration call of one function (the others are fixed).
#[derive(Debug)]
pub struct RegisterCall {
    /// The exported symbol.
    pub procedure: String,
    /// The type text: the result and each argument are XLOPER12 values (`Q`).
    pub type_text: String,
    /// The name in the worksheet.
    pub function_text: String,
    /// The argument names, with commas.
    pub argument_text: String,
    /// The category.
    pub category: &'static str,
    /// The help text of the function.
    pub help: String,
    /// The help text of each argument.
    pub arg_help: Vec<String>,
}

/// The registration data of a function.
#[must_use]
pub fn register_call(s: &Spec) -> RegisterCall {
    RegisterCall {
        procedure: s.symbol.to_string(),
        type_text: format!("Q{}", "Q".repeat(s.args.len())),
        function_text: s.name.to_string(),
        argument_text: s.args.iter().map(|a| a.name).collect::<Vec<_>>().join(","),
        category: CATEGORY,
        help: s.help.to_string(),
        arg_help: s.args.iter().map(|a| a.help.to_string()).collect(),
    }
}

#[cfg(not(windows))]
fn register_all() -> i32 {
    // There is no Excel in this process.
    0
}

#[cfg(windows)]
fn register_all() -> i32 {
    host::register_all()
}

#[cfg(windows)]
mod host {
    use super::{FUNCTIONS, register_call, text_units};
    use super::{XLBIT_XL_FREE, XLTYPE_MISSING, XLTYPE_NUM, XLTYPE_STR, XlValue, Xloper12};
    use core::ffi::c_void;

    type Excel12 = unsafe extern "system" fn(i32, i32, *mut *mut Xloper12, *mut Xloper12) -> i32;
    const XLF_REGISTER: i32 = 149;
    const XL_FREE: i32 = 0x4000;
    const XL_GET_NAME: i32 = 0x4009;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }

    /// The call-back of the host program (Excel), found by name.
    fn callback() -> Option<Excel12> {
        // SAFETY: a null name gives the module of the host program; the result is checked.
        let module = unsafe { GetModuleHandleW(core::ptr::null()) };
        if module.is_null() {
            return None;
        }
        // SAFETY: `module` is a valid module handle and the name ends with 0.
        let p = unsafe { GetProcAddress(module, c"MdCallBack12".as_ptr().cast()) };
        if p.is_null() {
            return None;
        }
        // SAFETY: Excel documents this export with the signature of `Excel12`.
        Some(unsafe { core::mem::transmute::<*mut c_void, Excel12>(p) })
    }

    fn text(buffers: &mut Vec<Box<[u16]>>, s: &str) -> Xloper12 {
        let mut b = text_units(s);
        let p = b.as_mut_ptr();
        buffers.push(b);
        Xloper12 {
            val: XlValue { str_: p },
            xltype: XLTYPE_STR,
        }
    }

    pub(crate) fn register_all() -> i32 {
        let Some(call) = callback() else { return 0 };
        let mut dll = Xloper12::empty(0);
        // SAFETY: `call` is the Excel call-back; the result structure is ours.
        if unsafe { call(XL_GET_NAME, 0, core::ptr::null_mut(), &raw mut dll) } != 0 {
            return 0;
        }
        for spec in FUNCTIONS {
            let r = register_call(spec);
            let mut buffers = Vec::new();
            let mut items = vec![
                text(&mut buffers, &r.procedure),
                text(&mut buffers, &r.type_text),
                text(&mut buffers, &r.function_text),
                text(&mut buffers, &r.argument_text),
                Xloper12 {
                    val: XlValue { num: 1.0 },
                    xltype: XLTYPE_NUM,
                },
                text(&mut buffers, r.category),
                Xloper12::empty(XLTYPE_MISSING),
                Xloper12::empty(XLTYPE_MISSING),
                text(&mut buffers, &r.help),
            ];
            for h in &r.arg_help {
                items.push(text(&mut buffers, h));
            }
            let mut ptrs: Vec<*mut Xloper12> = vec![&raw mut dll];
            ptrs.extend(items.iter_mut().map(core::ptr::from_mut));
            let mut res = Xloper12::empty(0);
            let n = i32::try_from(ptrs.len()).unwrap_or(0);
            // SAFETY: the pointers refer to structures and buffers that live until the end of this loop pass.
            unsafe { call(XLF_REGISTER, n, ptrs.as_mut_ptr(), &raw mut res) };
            if res.xltype & XLBIT_XL_FREE != 0 {
                let mut p: *mut Xloper12 = &raw mut res;
                // SAFETY: the result belongs to Excel, which releases it with `xlFree`.
                unsafe {
                    call(
                        XL_FREE,
                        1,
                        &raw mut p,
                        core::ptr::from_mut(&mut Xloper12::empty(0)),
                    )
                };
            }
        }
        let mut p: *mut Xloper12 = &raw mut dll;
        // SAFETY: the name text belongs to Excel, which releases it with `xlFree`.
        unsafe {
            call(
                XL_FREE,
                1,
                &raw mut p,
                core::ptr::from_mut(&mut Xloper12::empty(0)),
            )
        };
        1
    }
}
