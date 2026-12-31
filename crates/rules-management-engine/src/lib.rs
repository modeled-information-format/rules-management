//! Loads rules and preferences for AI assistants from layers, and assembles the
//! set that fits a project.

mod assembly;
mod categories;
mod checker;
mod config;
mod document;
mod engine;
mod error;
mod folder;
mod folders;
mod git;
mod languages;
mod layer;
mod pending;
mod problem;
mod project;
mod scale;
mod text;
mod trailer;

pub use assembly::{AssembledSet, Origin, Selected, Undecided};
pub use categories::{Categories, Category};
pub use config::{GitChoices, GitSettings, UserFile};
pub use document::{Entry, EntryKind, RuleId, RuleIdError, Waiver};
pub use engine::{Engine, Sources, View};
pub use error::{EngineError, PROBLEM_BASE};
pub use folders::Folders;
pub use layer::{Fault, Layer};
pub use problem::{Applicability, Problem, SuggestedFix};
pub use scale::{RiskScale, Tier};
pub use text::PART_LIMIT;
pub use trailer::NewCommit;
