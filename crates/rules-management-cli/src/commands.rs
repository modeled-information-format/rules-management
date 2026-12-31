//! The commands.

use std::io::IsTerminal;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rules_management_engine::{Engine, EngineError, Folders, Sources, UserFile, View};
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

fn sources(args: &SourceArgs) -> Result<Sources, EngineError> {
    let folders = Folders::new(|name| std::env::var_os(name));
    let file = match folders.user_file() {
        Some(path) => UserFile::read(&path)?,
        None => UserFile::default(),
    };
    let here = args.project.clone().map_or_else(std::env::current_dir, Ok);
    let absolute = here.and_then(std::path::absolute);
    let here = absolute.map_err(|source| EngineError::Read {
        path: ".".to_owned(),
        source,
    })?;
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
    let today = TimeZone::UTC.to_datetime(Timestamp::now()).date();
    let set = Engine::new()?.assemble(&sources(args)?, view, today)?;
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
