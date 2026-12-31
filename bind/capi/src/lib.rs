//! C API for `asoboy`.
//!
//! This crate compiles to a static and a dynamic library, both named `asoboy`,
//! for use from C. The corresponding declarations are in `include/asoboy.h`,
//! and must be kept in sync with this crate.
//!
//! This crate is not intended for use as a Rust library dependency.

#![warn(clippy::pedantic)]

use std::ffi::c_char;

pub mod cart;
pub mod emu;
pub mod err;
pub mod log;

/// Gets the library version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn asoboy_version() -> *const c_char {
    const_str::raw_cstr!(asoboy::VERSION)
}

#[cfg(test)]
mod tests;
