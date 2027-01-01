//! Why the engine could not do what was asked.

use crate::layer::Fault;
use crate::problem::{Applicability, Problem, SuggestedFix};

/// The page that describes every type of problem.
pub const PROBLEM_BASE: &str = "https://github.com/modeled-information-format/rules-management/blob/main/docs/reference/rules-errors.md";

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
    /// The user's file names organization layers in a way that cannot be used.
    #[error("the organization layers in the user's file cannot be used: {}", .faults.join("; "))]
    Mounts {
        /// What is wrong with each mount.
        faults: Vec<String>,
    },
    /// The artifact of an organization layer is not there, or is not what its digest names.
    #[error("the artifact of the organization layer '{name}' cannot be used: {reason}")]
    Artifact {
        /// The layer.
        name: String,
        /// What is wrong.
        reason: String,
    },
    /// The artifact of an organization layer could not be fetched.
    #[error("the artifact of the organization layer '{name}' could not be fetched: {reason}")]
    Fetch {
        /// The layer.
        name: String,
        /// What is wrong.
        reason: String,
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
    /// The folder cannot be a project, and one is needed.
    #[error("there is no project here, because the home folder cannot be one")]
    NoProject,
    /// A change would make the rules invalid.
    #[error("nothing was changed: {}", .faults.join("; "))]
    ChangeRefused {
        /// What is wrong with it.
        faults: Vec<String>,
    },
    /// A file could not be written.
    #[error("cannot write '{path}': {source}")]
    Save {
        /// The file.
        path: String,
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

/// The slug, title, status and exit code of a type of problem.
type Kind = (&'static str, &'static str, u16, u8);

impl EngineError {
    /// The same failure as a problem.
    #[must_use]
    pub fn problem(&self) -> Problem {
        let (slug, title, status, exit_code) = self.kind();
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
                description: self.fix().to_owned(),
                applicability,
            },
            code_actions: Vec::new(),
            faults,
        }
    }

    /// What every occurrence of this type has in common.
    const fn kind(&self) -> Kind {
        match self {
            Self::NoHome { .. } => ("no-home-folder", "No home folder", 500, 4),
            Self::ProjectFolder { .. } => (
                "project-folder-missing",
                "The project folder is missing",
                404,
                4,
            ),
            Self::Read { .. } => ("file-unreadable", "A file cannot be read", 500, 4),
            Self::UserFile { .. } => ("user-file-invalid", "The user's file is not valid", 400, 4),
            Self::Mounts { .. } => (
                "organization-layers-invalid",
                "The organization layers are not named correctly",
                400,
                4,
            ),
            Self::Artifact { .. } => ("artifact-refused", "An artifact was refused", 422, 4),
            Self::Fetch { .. } => (
                "artifact-not-fetched",
                "An artifact was not fetched",
                502,
                5,
            ),
            Self::LayerName { .. } => {
                ("layer-name-invalid", "The name of a layer is taken", 400, 4)
            },
            Self::Refused { .. } => ("rules-refused", "Rules were refused", 422, 4),
            Self::Part { .. } => ("part-missing", "The text has no such part", 404, 2),
            Self::TrunkOff { .. } => ("trunk-reading-off", "Trunk reading is off", 400, 2),
            Self::Write { .. } => ("output-failed", "The output cannot be written", 500, 5),
            Self::NoProject => ("no-project", "There is no project", 400, 4),
            Self::ChangeRefused { .. } => ("change-refused", "A change was refused", 422, 4),
            Self::Save { .. } => ("file-unwritable", "A file cannot be written", 500, 5),
            // The commit goes on, so this is no failure of the program.
            Self::Trailer { .. } => ("trailer-not-added", "No trailer was added", 422, 0),
            Self::Git { .. } => ("git-failed", "Git failed", 500, 5),
            Self::Ontology { .. } => (
                "ontology-unusable",
                "The ontology in the program cannot be used",
                500,
                70,
            ),
        }
    }

    /// What to do about it.
    const fn fix(&self) -> &'static str {
        match self {
            Self::NoHome { .. } => {
                "set HOME, or XDG_CONFIG_HOME, XDG_DATA_HOME and XDG_STATE_HOME, to full paths"
            },
            Self::ProjectFolder { .. } => "name a folder that exists with --project",
            Self::Read { .. } => "check that the path exists and that you may read it",
            Self::UserFile { .. } => "correct the file, or remove the line",
            Self::Mounts { .. } => "correct each [[mount]] table in the user's file",
            Self::Artifact { .. } => {
                "correct the [[mount]] table of the layer in the user's file, or get the artifact again"
            },
            Self::Fetch { .. } => {
                "check the network, skopeo, and the [registry] table in the user's file, or copy the artifact to a folder and name that"
            },
            Self::LayerName { .. } => {
                "choose a name that no other layer has, and not 'user' or 'project'"
            },
            Self::Refused { .. } => "correct each file, then run 'rules-management check'",
            Self::Part { .. } => "name a part from 1 to the number of parts",
            Self::TrunkOff { .. } => "add --git-trunk, or leave out --git-trunk-ref",
            Self::Write { .. } => "check that the disk has room and that the target can be written",
            Self::NoProject => {
                "start the server in the folder of a project, or name one with --project"
            },
            Self::ChangeRefused { .. } => "correct what the message names, and try again",
            Self::Save { .. } => "check that the disk has room and that you may write there",
            Self::Trailer { .. } => "correct what the message names, then amend the commit",
            Self::Git { .. } => {
                "correct what git reports, or turn off what needs it with --no-git-trunk and --no-git-trailer"
            },
            Self::Ontology { .. } => "report this as a bug",
        }
    }
}
