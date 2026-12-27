//! Emulate provided ROM.

use anyhow::Context as _;
use const_str::concat;
use log::trace;
use meld::Meld;

use crate::err::Result;
use crate::{app, cfg};

pub mod cli;

pub use self::cli::Cli;

/// Subcommand name.
pub const NAME: &str = concat!(crate::NAME, "-run");

/// [`Run`](crate::cli::Command::Run) entrypoint.
pub fn main(mut args: Cli) -> Result<()> {
    // Load configuration
    args.cfg.data.meld({
        // Parse config from file
        cfg::load(&args.cfg.path)?
    });
    // Initialize logger
    crate::log::init(args.cfg.data.log.as_deref()).context("logger initialization failed")?;
    // Log arguments
    trace!("{args:#?}");

    // Run application
    app::run(&args).map_err(Into::into)
}
