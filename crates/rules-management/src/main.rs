//! The program `rules-management`: the MCP server, and the commands for people and hooks.

mod args;
mod commands;
mod output;

use std::ffi::OsString;
use std::process::ExitCode;

use clap::{ArgMatches, FromArgMatches, Subcommand};
use rules_management_engine::EngineError;

use crate::args::Command;

fn main() -> ExitCode {
    let app = rules_management::app();
    let server = app.command();
    let first = std::env::args_os().nth(1);
    let is_transport = |name: &OsString| {
        name.to_str()
            .and_then(|name| server.find_subcommand(name))
            .is_some()
    };
    // The server reads its own options, so that a mistake in them is a problem for programs to read.
    if first
        .as_ref()
        .map_or_else(|| !server.has_subcommands(), is_transport)
    {
        return app.main();
    }
    let all = Command::augment_subcommands(server).subcommand_required(true);
    let matches: ArgMatches = all.get_matches();
    match Command::from_arg_matches(&matches) {
        Ok(command) => run(command),
        Err(error) => error.exit(),
    }
}

fn run(command: Command) -> ExitCode {
    let result = match command {
        Command::Check { sources, format } => commands::check(&sources, format),
        Command::Show {
            sources,
            working,
            part,
            format,
        } => commands::show(&sources, working, part, format),
        Command::Record {
            sources,
            log,
            message,
        } => return recorded(commands::record(&sources, log, message)),
        Command::RecordCommit { sources, log } => {
            return recorded(commands::record_commit(&sources, log));
        },
        Command::Hook { format } => Ok(commands::hook(format)),
    };
    match result {
        Ok(output) => output::print(&output),
        Err(error) => output::fail(&error.problem()),
    }
}

/// A commit goes on, whatever happened to its record.
fn recorded(result: Result<(), EngineError>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => output::warn(error.problem()),
    }
}
