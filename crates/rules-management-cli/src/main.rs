//! The program `rules-management`.

mod args;
mod commands;
mod output;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = args::Args::parse();
    let result = match args.command {
        args::Command::Check { sources, format } => commands::check(&sources, format),
        args::Command::Show {
            sources,
            working,
            part,
            format,
        } => commands::show(&sources, working, part, format),
        args::Command::Record { sources, message } => {
            return match commands::record(&sources, message) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => output::warn(error.problem()),
            };
        },
        args::Command::Hook { format } => Ok(commands::hook(format)),
    };
    match result {
        Ok(output) => output::print(&output),
        Err(error) => output::fail(&error.problem()),
    }
}
