//! Command-line interface.

use super::NAME;
pub use crate::exe::docs::cli::Command;

/// Open a command's manual page.
#[derive(Debug)]
#[derive(clap::Parser)]
#[command(name = NAME)]
#[command(flatten_help = true)]
#[group(id = "man::Cli")]
pub struct Cli {
    /// Subcommand to document.
    #[arg(value_name = "COMMAND")]
    pub cmd: Option<Command>,
}
