//! WebAssembly bindings for `asoboy`.
//!
//! This crate compiles to a `cdylib` and is packaged for WASM as `asoboy` via
//! [`wasm-bindgen`]. It exposes the core emulator API to JavaScript on
//! browsers.
//!
//! A browser-compatible logging backend is initialized automatically when the
//! module loads.
//!
//! [`wasm-bindgen`]: https://wasm-bindgen.github.io/wasm-bindgen/

#![warn(clippy::pedantic)]

use wasm_bindgen::prelude::*;

pub mod cart;
pub mod emu;
pub mod err;
pub mod log;

/// Initializes the module.
///
/// Called automatically when the module loads.
#[wasm_bindgen(start)]
fn start() {
    // Report panics
    console_error_panic_hook::set_once();
    // Initialize logger
    console_log::init().expect("error initializing logger");
}

/// Gets the library version.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    asoboy::VERSION.to_string()
}
