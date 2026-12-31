//! The program `rules-management`.

mod args;
mod commands;
mod output;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = args::Args::parse();
    let result = match args.command {
        args::Command::Check { format } => commands::check(&args.sources, format),
        args::Command::Show {
            working,
            part,
            format,
        } => commands::show(&args.sources, working, part, format),
        args::Command::Hook { format } => Ok(commands::hook(format)),
    };
    match result {
        Ok(output) => output::print(&output),
        Err(error) => output::fail(&error.problem()),
    }
}
