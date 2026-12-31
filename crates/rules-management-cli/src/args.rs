//! The command line.

use std::path::PathBuf;

use clap::{Args as Group, Parser, Subcommand, ValueEnum};
use rules_management_engine::GitChoices;

/// Checks and shows the rules and preferences for AI assistants in a project.
#[derive(Debug, Parser)]
#[command(name = "rules-management", version)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

/// The form of the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// For people.
    Pretty,
    /// For programs.
    Json,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check every layer and the project file, and print every fault. Ends with 1 if there is one.
    Check {
        #[command(flatten)]
        sources: SourceArgs,
        /// Default: pretty on a terminal, else json.
        #[arg(long)]
        format: Option<Format>,
    },
    /// Print the rules for the project.
    Show {
        #[command(flatten)]
        sources: SourceArgs,
        /// Use the project's files in the working folder, also when trunk reading is on.
        #[arg(long)]
        working: bool,
        /// The part to print, if the text is longer than 25,000 characters.
        #[arg(long, value_name = "NUMBER", default_value_t = 1)]
        part: usize,
        /// Default: pretty, which is the text that an assistant gets.
        #[arg(long)]
        format: Option<Format>,
    },
    /// Add a trailer to a commit message that points to the rules in force. For a Git hook.
    /// Does nothing unless the trailer is switched on. Never stops a commit.
    Record {
        #[command(flatten)]
        sources: SourceArgs,
        /// The file with the message, which Git names to the hook.
        #[arg(value_name = "FILE")]
        message: PathBuf,
    },
    /// Print the text for a session start. Reads no file.
    Hook {
        /// Default: pretty on a terminal, else json, which Claude Code reads.
        #[arg(long)]
        format: Option<Format>,
    },
}

/// Where the rules come from.
#[derive(Debug, Group)]
pub struct SourceArgs {
    /// The project's folder. Default: the nearest folder upward with a project file or a `.git`.
    #[arg(long, value_name = "FOLDER")]
    pub project: Option<PathBuf>,
    #[command(flatten)]
    trunk: TrunkArgs,
    #[command(flatten)]
    trailer: TrailerArgs,
}

#[derive(Debug, Group)]
struct TrunkArgs {
    /// Read the project's rules from the trunk. Off by default. Runs `git`, and never fetches.
    #[arg(long, overrides_with = "no_git_trunk")]
    git_trunk: bool,
    /// Read the project's rules from the working folder, whatever the user's file says.
    #[arg(long, overrides_with = "git_trunk")]
    no_git_trunk: bool,
    /// The trunk, such as origin/develop. Needs trunk reading. Default: the branch that origin/HEAD names.
    #[arg(long, value_name = "REF")]
    git_trunk_ref: Option<String>,
}

#[derive(Debug, Group)]
struct TrailerArgs {
    /// Let `record` add a trailer to a commit. Off by default. Runs `git`.
    #[arg(long, overrides_with = "no_git_trailer")]
    git_trailer: bool,
    /// Add no trailer, whatever the user's file says.
    #[arg(long, overrides_with = "git_trailer")]
    no_git_trailer: bool,
}

impl SourceArgs {
    /// The switches that were given.
    pub fn git(&self) -> GitChoices {
        let choice = |on: bool, off: bool| (on || off).then_some(on);
        GitChoices {
            trunk: choice(self.trunk.git_trunk, self.trunk.no_git_trunk),
            trailer: choice(self.trailer.git_trailer, self.trailer.no_git_trailer),
            trunk_ref: self.trunk.git_trunk_ref.clone(),
        }
    }
}
