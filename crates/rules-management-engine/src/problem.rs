//! The form in which a failure leaves the program (RFC 9457).

use serde::Serialize;

use crate::layer::Fault;

/// How sure a suggested fix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    /// The fix is probably right.
    MaybeIncorrect,
    /// Nobody can say.
    Unspecified,
}

/// What to do about a problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestedFix {
    /// The step, in words.
    pub description: String,
    /// How sure it is.
    pub applicability: Applicability,
}

/// One failure, for people and for programs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// The address of the page about this type of problem.
    #[serde(rename = "type")]
    pub type_uri: String,
    /// The name of the type.
    pub title: &'static str,
    /// The closest HTTP status.
    pub status: u16,
    /// What happened this time.
    pub detail: String,
    /// The exit code of the program.
    pub exit_code: u8,
    /// Seconds to wait before another try, if that can help.
    pub retry_after: Option<u32>,
    /// What to do.
    pub suggested_fix: SuggestedFix,
    /// Edits that a tool could make. There are none yet.
    pub code_actions: Vec<String>,
    /// The faults of the documents, if they are the cause.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<Fault>,
}
