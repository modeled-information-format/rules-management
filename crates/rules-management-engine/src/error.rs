//! Why the engine could not do what was asked.

use crate::layer::Fault;
use crate::problem::{Applicability, Problem, SuggestedFix};

/// The page that describes every type of problem.
pub const PROBLEM_BASE: &str = "https://github.com/modeled-information-format/rules-management/blob/main/docs/reference/errors.md";

/// Why the engine could not do what was asked.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EngineError {
    /// No home folder is known, and it is needed.
    #[error("no home folder is known, so the folder for '{purpose}' cannot be found")]
    NoHome {
        /// What the folder is for.
        purpose: &'static str,
    },
    /// The project folder is not there.
    #[error("the project folder '{path}' is not a folder")]
    ProjectFolder {
        /// The folder.
        path: String,
    },
    /// A file or folder could not be read.
    #[error("cannot read '{path}': {source}")]
    Read {
        /// The file or folder.
        path: String,
        /// The cause.
        source: std::io::Error,
    },
    /// The user's file is not valid.
    #[error("the user's file '{path}' is not valid: {message}")]
    UserFile {
        /// The file.
        path: String,
        /// What is wrong.
        message: String,
    },
    /// The user's file names organization layers, which cannot be read yet.
    #[error("the user's file names organization layers, which this version cannot read: {names}")]
    OrganizationLayers {
        /// The names.
        names: String,
    },
    /// An organization layer has no name, or one that another layer has.
    #[error("an organization layer cannot have the name '{name}': it is empty or taken")]
    LayerName {
        /// The name.
        name: String,
    },
    /// Documents or the project file were refused.
    #[error("{}", refused(.faults))]
    Refused {
        /// Each fault.
        faults: Vec<Fault>,
    },
    /// The text has no such part.
    #[error("there is no part {part}, because the text has {parts}")]
    Part {
        /// The number that was asked for.
        part: usize,
        /// How many there are.
        parts: usize,
    },
    /// A trunk is named, and trunk reading is off.
    #[error("the trunk '{name}' is named, but trunk reading is off")]
    TrunkOff {
        /// The trunk.
        name: String,
    },
    /// The output could not be written.
    #[error("cannot write the output: {source}")]
    Write {
        /// The cause.
        source: std::io::Error,
    },
    /// The trailer of a commit could not be made.
    #[error("no trailer was added to the commit: {message}")]
    Trailer {
        /// What is wrong.
        message: String,
    },
    /// Git could not be used.
    #[error("git failed: {message}")]
    Git {
        /// What git said.
        message: String,
    },
    /// The ontologies inside the program cannot be used, which is a bug.
    #[error("the ontology in the program cannot be used: {source}")]
    Ontology {
        /// The cause.
        #[from]
        source: mif_ontology::OntologyError,
    },
}

fn refused(faults: &[Fault]) -> String {
    let list: Vec<String> = faults.iter().map(ToString::to_string).collect();
    let noun = if list.len() == 1 { "fault" } else { "faults" };
    format!("{} {noun} in the rules: {}", list.len(), list.join("; "))
}

/// The slug, title, status and exit code of a type of problem, and what to do.
type Kind = (&'static str, &'static str, u16, u8, &'static str);

impl EngineError {
    /// The same failure as a problem.
    #[must_use]
    pub fn problem(&self) -> Problem {
        let (slug, title, status, exit_code, fix) = self.kind();
        let applicability = if exit_code == 70 {
            Applicability::Unspecified
        } else {
            Applicability::MaybeIncorrect
        };
        let faults = match self {
            Self::Refused { faults } => faults.clone(),
            _ => Vec::new(),
        };
        Problem {
            type_uri: format!("{PROBLEM_BASE}#{slug}"),
            title,
            status,
            detail: self.to_string(),
            exit_code,
            retry_after: None,
            suggested_fix: SuggestedFix {
                description: fix.to_owned(),
                applicability,
            },
            code_actions: Vec::new(),
            faults,
        }
    }

    /// What every occurrence of this type has in common.
    const fn kind(&self) -> Kind {
        match self {
            Self::NoHome { .. } => (
                "no-home-folder",
                "No home folder",
                500,
                4,
                "set HOME, or XDG_CONFIG_HOME and XDG_DATA_HOME, to full paths",
            ),
            Self::ProjectFolder { .. } => (
                "project-folder-missing",
                "The project folder is missing",
                404,
                4,
                "name a folder that exists with --project",
            ),
            Self::Read { .. } => (
                "file-unreadable",
                "A file cannot be read",
                500,
                4,
                "check that the path exists and that you may read it",
            ),
            Self::UserFile { .. } => (
                "user-file-invalid",
                "The user's file is not valid",
                400,
                4,
                "correct the file, or remove the line",
            ),
            Self::OrganizationLayers { .. } => (
                "organization-layers-unavailable",
                "Organization layers cannot be read yet",
                501,
                4,
                "remove 'layers' from the user's file until a version can read them",
            ),
            Self::LayerName { .. } => (
                "layer-name-invalid",
                "The name of a layer is taken",
                400,
                4,
                "choose a name that no other layer has, and not 'user' or 'project'",
            ),
            Self::Refused { .. } => (
                "rules-refused",
                "Rules were refused",
                422,
                4,
                "correct each file, then run 'rules-management check'",
            ),
            Self::Part { .. } => (
                "part-missing",
                "The text has no such part",
                404,
                2,
                "name a part from 1 to the number of parts",
            ),
            Self::TrunkOff { .. } => (
                "trunk-reading-off",
                "Trunk reading is off",
                400,
                2,
                "add --git-trunk, or leave out --git-trunk-ref",
            ),
            Self::Write { .. } => (
                "output-failed",
                "The output cannot be written",
                500,
                5,
                "check that the disk has room and that the target can be written",
            ),
            // The commit goes on, so this is no failure of the program.
            Self::Trailer { .. } => (
                "trailer-not-added",
                "No trailer was added",
                422,
                0,
                "correct what the message names, then amend the commit",
            ),
            Self::Git { .. } => (
                "git-failed",
                "Git failed",
                500,
                5,
                "correct what git reports, or turn off what needs it with --no-git-trunk and --no-git-trailer",
            ),
            Self::Ontology { .. } => (
                "ontology-unusable",
                "The ontology in the program cannot be used",
                500,
                70,
                "report this as a bug",
            ),
        }
    }
}
