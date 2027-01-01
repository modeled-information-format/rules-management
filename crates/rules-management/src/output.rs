//! Writing results and problems.

use std::io::{ErrorKind, IsTerminal, Write};
use std::process::ExitCode;

use rules_management_engine::{EngineError, Problem};

/// The result of a command.
pub struct Output {
    /// What goes to standard output.
    pub text: String,
    /// Whether a check found something.
    pub has_findings: bool,
}

/// Prints a result, and gives the exit code.
pub fn print(output: &Output) -> ExitCode {
    let mut stream = std::io::stdout().lock();
    let written = stream
        .write_all(output.text.as_bytes())
        .and_then(|()| stream.flush());
    match written {
        // The reader, such as `head`, had enough.
        Err(source) if source.kind() != ErrorKind::BrokenPipe => {
            fail(&EngineError::Write { source }.problem())
        },
        _ => ExitCode::from(u8::from(output.has_findings)),
    }
}

/// Prints a problem to standard error, and gives its exit code.
pub fn fail(problem: &Problem) -> ExitCode {
    let mut stream = std::io::stderr().lock();
    let text = if stream.is_terminal() {
        let fix = &problem.suggested_fix.description;
        format!("Error: {}\n  Fix: {fix}\n", problem.detail)
    } else {
        json(problem)
    };
    // There is nowhere left to report that this failed.
    let _ = stream.write_all(text.as_bytes());
    ExitCode::from(problem.exit_code)
}

/// Prints a problem that does not stop the caller.
pub fn warn(mut problem: Problem) -> ExitCode {
    problem.exit_code = 0;
    fail(&problem)
}

/// `value` as JSON, with a line end.
pub fn json(value: &impl serde::Serialize) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default() + "\n"
}
