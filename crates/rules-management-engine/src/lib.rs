//! Loads rules and preferences for AI assistants from layers, and assembles the
//! set that fits a project.

mod artifact;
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
mod record;
mod save;
mod scale;
mod setup;
mod text;
mod trailer;
mod write;

pub use artifact::{Artifact, Artifacts, NotRead};
pub use assembly::{AssembledSet, Explained, Origin, Selected, Undecided, Use};
pub use categories::{Categories, Category};
pub use config::{GitChoices, GitSettings, MountTable, RegistryFiles, UserFile};
pub use document::{Entry, EntryKind, RuleId, RuleIdError, Waiver};
pub use engine::{Choices, Engine, Sources, View};
pub use error::{EngineError, PROBLEM_BASE};
pub use folders::Folders;
pub use layer::{Fault, Layer};
pub use problem::{Applicability, Problem, SuggestedFix};
pub use save::{Change, Draft, Owner, Plan};
pub use scale::{RiskScale, Tier};
pub use setup::{Offer, Question};
pub use text::PART_LIMIT;
pub use trailer::{AuditLog, NewCommit};
