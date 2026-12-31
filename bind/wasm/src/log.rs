//! Logging.

use serde::Deserialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

use crate::err::Result;

/// Logging levels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[derive(Deserialize, Tsify)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// Disables logging.
    ///
    /// A level lower than all log levels.
    Off,
    /// Errors.
    ///
    /// Designates very serious errors.
    Error,
    /// Warnings.
    ///
    /// Designates hazardous situations.
    Warn,
    /// Information.
    ///
    /// Designates useful information.
    Info,
    /// Diagnostics.
    ///
    /// Designates lower priority information.
    Debug,
    /// Verbose diagnostics.
    ///
    /// Designates very low priority, often extremely verbose, information.
    Trace,
}

#[rustfmt::skip]
impl From<LogLevel> for log::LevelFilter {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Off   => log::LevelFilter::Off,
            LogLevel::Error => log::LevelFilter::Error,
            LogLevel::Warn  => log::LevelFilter::Warn,
            LogLevel::Info  => log::LevelFilter::Info,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Trace => log::LevelFilter::Trace,
        }
    }
}

/// Sets the global maximum log level.
///
/// Applies to the entire module, and may be called at any time. Messages above
/// this level are discarded. The default is [`LogLevel::Info`].
///
/// # Errors
///
/// Returns an error if the level is invalid.
#[wasm_bindgen(js_name = setLogLevel)]
pub fn set_log_level(level: &Ts<LogLevel>) -> Result<()> {
    log::set_max_level(level.to_rust()?.into());
    Ok(())
}
