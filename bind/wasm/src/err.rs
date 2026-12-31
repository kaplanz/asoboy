//! Error handling.

use std::{error, io};

use asoboy::core::cart;
use js_sys::ErrorOptions;
use wasm_bindgen::prelude::*;

/// A convenient type alias for [`Result`](std::result::Result).
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error caused by calling a library function.
///
/// Thrown as a JavaScript [`Error`](js_sys::Error), with the underlying error,
/// if any, as its `cause`.
#[derive(Debug)]
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Invalid buffer size.
    #[error("invalid buffer size (found {found}, expected {expected})")]
    Buf { found: usize, expected: usize },
    /// Input/output error.
    #[error(transparent)]
    Ioput(#[from] io::Error),
    /// Conversion error.
    #[error(transparent)]
    Tsify(#[from] tsify::Error),
    /// Cartridge error.
    #[error(transparent)]
    Cart(#[from] cart::Error),
}

impl From<Error> for JsValue {
    fn from(err: Error) -> Self {
        convert(&err).into()
    }
}

/// Converts an error into a JavaScript error, along with its causes.
fn convert(err: &dyn error::Error) -> js_sys::Error {
    let msg = err.to_string();
    match err.source() {
        Some(err) => {
            js_sys::Error::new_with_error_options(&msg, &ErrorOptions::new(&convert(err).into()))
        }
        None => js_sys::Error::new(&msg),
    }
}
