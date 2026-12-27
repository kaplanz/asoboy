//! Command-line interface.

use std::path::Path;

use clap::ValueEnum;
use clap_complete::Shell;

use super::NAME;

/// Generate support files.
#[derive(Debug)]
#[derive(clap::Parser)]
#[command(name = NAME)]
#[command(arg_required_else_help = true)]
#[command(flatten_help = true)]
#[group(id = "docs::Cli")]
pub struct Cli {
    /// Document type.
    #[command(subcommand)]
    pub doc: Document,
}

/// Generated document.
#[derive(Debug)]
#[derive(clap::Subcommand)]
#[command(disable_help_subcommand = true)]
#[non_exhaustive]
pub enum Document {
    /// Generate configuration file.
    #[command(name = "config")]
    #[command(visible_alias = "cfg")]
    #[command(disable_help_flag = true)]
    Cfg,
    /// Generate shell completions.
    #[command(name = "completions")]
    #[command(visible_alias = "cmp")]
    #[command(disable_help_flag = true)]
    Cmp {
        /// Shell to generate completions for.
        #[arg(env = "SHELL")]
        #[arg(value_parser = |s: &str| {
            Shell::from_str(s, false).or_else(|_| {
                Path::new(s)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|name| Shell::from_str(name, false).ok())
                    .ok_or_else(|| format!("unknown shell: {s}"))
            })
        })]
        shell: Shell,
    },
    /// Generate manual pages.
    #[command(name = "manual")]
    #[command(visible_alias = "man")]
    #[command(disable_help_flag = true)]
    Man {
        /// Subcommand to document.
        #[arg(value_name = "COMMAND")]
        cmd: Option<Command>,
    },
}

/// Execution mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[derive(clap::ValueEnum)]
#[non_exhaustive]
pub enum Command {
    /// Check a cartridge ROM.
    #[value(name = "check")]
    #[value(alias = "c")]
    Chk,
    /// Run a cartridge ROM.
    #[value(alias = "r")]
    Run,
    /// Generate support files.
    Docs,
    /// Open a command's manual page.
    #[value(name = "help")]
    #[value(alias = "man")]
    Man,
}
