//! The command line.

use std::path::PathBuf;

use clap::{Args as Group, Subcommand, ValueEnum};
use rules_management::PlaceArgs;
use rules_management_engine::{Choices, GitChoices};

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
        #[command(flatten)]
        log: LogArgs,
        /// The file with the message, which Git names to the hook.
        #[arg(value_name = "FILE")]
        message: PathBuf,
    },
    /// Write the ID of the last commit to the audit log, if the commit has the trailer. For a Git hook.
    /// Does nothing unless the trailer is switched on.
    RecordCommit {
        #[command(flatten)]
        sources: SourceArgs,
        #[command(flatten)]
        log: LogArgs,
    },
    /// Print the text for a session start. Reads no file.
    Hook {
        /// Default: pretty on a terminal, else json, which Claude Code reads.
        #[arg(long)]
        format: Option<Format>,
    },
}

/// Where a record goes.
#[derive(Debug, Group)]
pub struct LogArgs {
    /// The audit log, which says which rules are behind each trailer. Default: `audit.jsonl` in
    /// `~/.local/state/rules-management`.
    #[arg(long, value_name = "FILE")]
    pub audit_file: Option<PathBuf>,
}

/// Where the rules come from.
#[derive(Debug, Group)]
pub struct SourceArgs {
    #[command(flatten)]
    place: PlaceArgs,
    #[command(flatten)]
    trailer: TrailerArgs,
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
    /// What was chosen.
    pub fn choices(&self) -> Choices {
        let (on, off) = (self.trailer.git_trailer, self.trailer.no_git_trailer);
        let place = self.place.choices();
        Choices {
            git: GitChoices {
                trailer: (on || off).then_some(on),
                ..place.git
            },
            ..place
        }
    }
}
