//! Error handling.

use std::any::Any;
use std::cell::RefCell;
use std::ffi::{CString, c_char};
use std::panic::{self, AssertUnwindSafe};
use std::{error, io, ptr};

use asoboy::core::cart;
use log::SetLoggerError;

thread_local! {
    /// Last error on this thread, borrowed by the caller.
    static LAST: RefCell<Option<Error>> = const { RefCell::new(None) };
}

/// Return codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[must_use]
pub enum Code {
    /// Success.
    Ok = 0,
    /// Failure.
    Err = -1,
}

/// A convenient type alias for [`Result`](std::result::Result).
pub(crate) type Result<T, E = ErrorKind> = std::result::Result<T, E>;

/// Library error.
///
/// Describes a single layer of an error, and owns its underlying cause. Never
/// modified once stored, so that callers may borrow from any layer.
#[derive(Debug)]
#[derive(thiserror::Error)]
#[error("{}", .msg.to_string_lossy())]
pub struct Error {
    /// Error message.
    msg: CString,
    /// Underlying cause.
    source: Option<Box<Error>>,
}

impl Error {
    /// Constructs a new `Error`, along with its causes.
    fn new(err: &dyn error::Error) -> Self {
        Self {
            msg: CString::new(err.to_string()).unwrap_or_default(),
            source: err.source().map(|err| Box::new(Self::new(err))),
        }
    }
}

/// An error caused by calling a library function.
#[derive(Debug)]
#[derive(thiserror::Error)]
pub(crate) enum ErrorKind {
    /// Internal error.
    #[error("internal error")]
    Panic(#[from] Panic),
    /// Null pointer.
    #[error("unexpected null pointer")]
    Null,
    /// Invalid argument.
    #[error("invalid argument")]
    Arg,
    /// Invalid buffer size.
    #[error("invalid buffer size (found {found}, expected {expected})")]
    Buf { found: usize, expected: usize },
    /// Input/output error.
    #[error(transparent)]
    Ioput(#[from] io::Error),
    /// Logging already initialized.
    #[error("logging already initialized")]
    Log(#[from] SetLoggerError),
    /// Cartridge error.
    #[error(transparent)]
    Cart(#[from] cart::Error),
}

/// Gets the last error on this thread.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn asoboy_error_last() -> *const Error {
    LAST.try_with(|last| last.borrow().as_ref().map_or(ptr::null(), ptr::from_ref))
        .unwrap_or(ptr::null())
}

/// Gets the underlying cause of an error.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `err` is not null, it must be a valid error from this library.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_error_source(err: *const Error) -> *const Error {
    // SAFETY: If not null, `err` must be a valid error.
    unsafe { err.as_ref() }
        .and_then(|err| err.source.as_deref())
        .map_or(ptr::null(), ptr::from_ref)
}

/// Gets a description of an error.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `err` is not null, it must be a valid error from this library.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_strerror(err: *const Error) -> *const c_char {
    // SAFETY: If not null, `err` must be a valid error.
    unsafe { err.as_ref() }.map_or(c"no error".as_ptr(), |err| err.msg.as_ptr())
}

/// Runs the supplied closure, forwarding an error code and catching any panics.
///
/// Panics are also stored as errors, since unwinding into C would abort.
pub(crate) fn catch(op: impl FnOnce() -> Result<()>) -> Code {
    // Catch unwinding
    let err = match panic::catch_unwind(AssertUnwindSafe(op)) {
        Ok(Ok(())) => return Code::Ok,
        Ok(Err(err)) => err,
        Err(err) => Panic::from(err).into(),
    };
    // Store last error
    let err = Error::new(&err);
    let _ = LAST.try_with(|last| last.replace(Some(err)));
    Code::Err
}

/// A caught panic.
#[derive(Debug)]
#[derive(thiserror::Error)]
#[error("{0}")]
pub(crate) struct Panic(String);

impl From<Box<dyn Any + Send>> for Panic {
    fn from(err: Box<dyn Any + Send>) -> Self {
        let msg: &str = if let Some(msg) = err.downcast_ref::<&'static str>() {
            msg
        } else if let Some(msg) = err.downcast_ref::<String>() {
            msg
        } else {
            "unknown panic"
        };
        Self(msg.to_string())
    }
}
