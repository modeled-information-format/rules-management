//! The commands.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use rules_management_engine::{
    Artifacts, AuditLog, Engine, EngineError, Folders, NewCommit, NotRead, Sources, View,
};
use rules_management_mounts::OciArtifacts;
use serde_json::json;

use crate::args::{Format, LogArgs, SourceArgs};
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

fn sources(engine: &mut Engine, args: &SourceArgs) -> Result<Sources, EngineError> {
    find(engine, &OciArtifacts, args)
}

/// The project and the switches, without the organization layers. A hook that has nothing to do must
/// not wait for a registry.
fn settings(engine: &mut Engine, args: &SourceArgs) -> Result<Sources, EngineError> {
    find(engine, &NotRead, args)
}

fn find(
    engine: &mut Engine,
    artifacts: &dyn Artifacts,
    args: &SourceArgs,
) -> Result<Sources, EngineError> {
    let folders = Folders::new(|name| std::env::var_os(name));
    let here = std::env::current_dir().map_err(|source| unreadable(Path::new("."), source))?;
    Sources::find(engine, artifacts, &folders, &here, &args.choices())
}

/// Checks every source.
pub fn check(args: &SourceArgs, format: Option<Format>) -> Result<Output, EngineError> {
    let mut engine = Engine::new()?;
    let sources = sources(&mut engine, args)?;
    let faults = engine.check(&sources)?;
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
    let mut engine = Engine::new()?;
    let sources = sources(&mut engine, args)?;
    let set = engine.assemble(&sources, view, today())?;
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
pub fn record(args: &SourceArgs, log: LogArgs, message: PathBuf) -> Result<(), EngineError> {
    let mut engine = Engine::new()?;
    if !settings(&mut engine, args)?.git.trailer {
        return Ok(());
    }
    let sources = sources(&mut engine, args)?;
    let commit = NewCommit {
        message,
        // Git makes a commit of some files from an index of its own.
        index: std::env::var_os("GIT_INDEX_FILE").map(PathBuf::from),
        folder: absolute(Path::new("."))?,
        // Git tells a hook in this way that it opens no editor.
        is_edited: std::env::var_os("GIT_EDITOR").is_none_or(|editor| editor != ":"),
    };
    engine.record(&sources, &commit, &audit_log(log)?)
}

/// Writes the ID of the last commit to the audit log.
pub fn record_commit(args: &SourceArgs, log: LogArgs) -> Result<(), EngineError> {
    let sources = settings(&mut Engine::new()?, args)?;
    Engine::record_commit(&sources, &absolute(Path::new("."))?, &audit_log(log)?)
}

fn audit_log(args: LogArgs) -> Result<AuditLog, EngineError> {
    let path = match args.audit_file {
        Some(path) => absolute(&path)?,
        None => Folders::new(|name| std::env::var_os(name)).audit_log()?,
    };
    let now = Timestamp::now();
    Ok(AuditLog { path, now })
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
