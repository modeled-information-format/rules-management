//! The commands.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use rules_management_engine::{Engine, EngineError, Folders, NewCommit, Sources, UserFile, View};
use serde_json::json;

use crate::args::{Format, SourceArgs};
use crate::output::{Output, json as to_json};

/// Facts and no orders: a client may take an order from a hook for an attack.
const HOOK: &str = "The rules and preferences for this project are in the MCP resource \
                    rules:///assembled on the server rules-management. Reading it returns the \
                    current set.";

fn by_terminal(format: Option<Format>) -> Format {
    format.unwrap_or_else(|| {
        if std::io::stdout().is_terminal() {
            Format::Pretty
        } else {
            Format::Json
        }
    })
}

fn unreadable(path: &Path, source: std::io::Error) -> EngineError {
    let path = path.display().to_string();
    EngineError::Read { path, source }
}

fn absolute(path: &Path) -> Result<PathBuf, EngineError> {
    std::path::absolute(path).map_err(|source| unreadable(path, source))
}

fn today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

fn sources(args: &SourceArgs) -> Result<Sources, EngineError> {
    let folders = Folders::new(|name| std::env::var_os(name));
    let file = match folders.user_file() {
        Some(path) => UserFile::read(&path)?,
        None => UserFile::default(),
    };
    let here = args.project.clone().map_or_else(std::env::current_dir, Ok);
    let here = here.map_err(|source| unreadable(Path::new("."), source))?;
    let here = absolute(&here)?;
    let project = if args.project.is_some() {
        folders.is_project(&here).then_some(here)
    } else {
        folders.project_of(&here)
    };
    Ok(Sources {
        organization: Vec::new(),
        user_rules: folders.user_rules()?,
        project,
        git: args.git().over(file.git)?,
    })
}

/// Checks every source.
pub fn check(args: &SourceArgs, format: Option<Format>) -> Result<Output, EngineError> {
    let faults = Engine::new()?.check(&sources(args)?)?;
    let text = match by_terminal(format) {
        Format::Json => to_json(&json!({ "faults": faults })),
        Format::Pretty if faults.is_empty() => "No faults.\n".to_owned(),
        Format::Pretty => {
            let lines: Vec<String> = faults.iter().map(ToString::to_string).collect();
            lines.join("\n") + "\n"
        },
    };
    let has_findings = !faults.is_empty();
    Ok(Output { text, has_findings })
}

/// Prints the assembled text.
pub fn show(
    args: &SourceArgs,
    working: bool,
    part: usize,
    format: Option<Format>,
) -> Result<Output, EngineError> {
    let view = if working {
        View::Working
    } else {
        View::InForce
    };
    let set = Engine::new()?.assemble(&sources(args)?, view, today())?;
    let text = set.part(part)?;
    let text = match format {
        Some(Format::Json) => {
            to_json(&json!({ "text": text, "part": part, "parts": set.parts().len() }))
        },
        _ => text,
    };
    Ok(Output {
        text,
        has_findings: false,
    })
}

/// Adds the trailer to the message of the commit that Git is making.
pub fn record(args: &SourceArgs, message: PathBuf) -> Result<(), EngineError> {
    let sources = sources(args)?;
    let commit = NewCommit {
        message,
        // Git makes a commit of some files from an index of its own.
        index: std::env::var_os("GIT_INDEX_FILE").map(PathBuf::from),
        folder: absolute(Path::new("."))?,
        // Git tells a hook in this way that it opens no editor.
        is_edited: std::env::var_os("GIT_EDITOR").is_none_or(|editor| editor != ":"),
    };
    Engine::new()?.record(&sources, &commit, today())
}

/// Prints the pointer to the rules.
pub fn hook(format: Option<Format>) -> Output {
    let text = match by_terminal(format) {
        Format::Pretty => format!("{HOOK}\n"),
        Format::Json => to_json(&json!({
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": HOOK,
            }
        })),
    };
    Output {
        text,
        has_findings: false,
    }
}
