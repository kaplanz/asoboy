//! Logging.

use std::ffi::{CString, c_char, c_int, c_void};

use log::{LevelFilter, Log, Metadata, Record};

use crate::err::{Code, ErrorKind, catch};

/// Logging callback.
pub type LogFn =
    unsafe extern "C" fn(ctx: *mut c_void, level: c_int, scope: *const c_char, msg: *const c_char);

/// Initializes logging.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `logger` is not null, it must be safe to call with `ctx` from any
///   thread until the process exits.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_log_init(logger: Option<LogFn>, ctx: *mut c_void) -> Code {
    catch(|| {
        let log = logger.ok_or(ErrorKind::Null)?;
        log::set_boxed_logger(Box::new(Logger { log, ctx }))?;
        Ok(())
    })
}

/// Sets the maximum logging level.
#[unsafe(no_mangle)]
pub extern "C" fn asoboy_log_set_level(level: c_int) {
    log::set_max_level(match level {
        ..=0 => LevelFilter::Off,
        1 => LevelFilter::Error,
        2 => LevelFilter::Warn,
        3 => LevelFilter::Info,
        4 => LevelFilter::Debug,
        5.. => LevelFilter::Trace,
    });
}

/// Logger forwarding to a callback.
#[derive(Debug)]
struct Logger {
    /// Function to call.
    log: LogFn,
    /// Pointer to pass to the function.
    ctx: *mut c_void,
}

// SAFETY: Callers of `asoboy_log_init` must ensure the callback can be called
// from any thread.
unsafe impl Send for Logger {}

// SAFETY: Callers of `asoboy_log_init` must ensure the callback can be called
// from any thread.
unsafe impl Sync for Logger {}

impl Log for Logger {
    fn enabled(&self, meta: &Metadata) -> bool {
        meta.level() <= log::max_level()
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        // Prepare log message
        let level = record.level() as c_int;
        let scope = CString::new(record.target()).unwrap_or_default();
        let msg = CString::new(record.args().to_string()).unwrap_or_default();
        // Forward log message
        //
        // SAFETY: Callers of `asoboy_log_init` must ensure the callback can be
        // called with `ctx` from any thread. Both strings outlive the call.
        unsafe { (self.log)(self.ctx, level, scope.as_ptr(), msg.as_ptr()) };
    }

    fn flush(&self) {}
}
