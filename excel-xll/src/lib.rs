//! Excel XLL add-in of `ricemath-constants`.
//!
//! `core` holds the worksheet functions as plain Rust (no Excel types); `xl` holds the XLOPER12 structs,
//! the exported functions that Excel calls, and the registration. The structs are written from the public
//! documentation of the Excel add-in interface; no SDK file is copied.
//!
//! `unsafe` is used only in `xl`, at the Excel boundary, each time with a `// SAFETY:` comment.
//! No panic goes through the boundary: each export catches it and gives `#VALUE!`.

pub mod core;
pub mod xl;
