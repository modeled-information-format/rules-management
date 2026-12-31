//! The project file and the project layer, from one place.

use std::path::Path;

use crate::checker::Checker;
use crate::config::ProjectFile;
use crate::error::EngineError;
use crate::folder::{Files, leads_out, read_documents, read_optional};
use crate::layer::{Fault, Layer};

/// The name of the project layer.
pub const PROJECT: &str = "project";
/// The folder of this program in a project.
pub const FOLDER: &str = ".config/rules-management";
/// The project file.
pub const FILE: &str = ".config/rules-management/config.toml";
/// The folder of the project's rules.
pub const RULES: &str = ".config/rules-management/rules";

/// The project's files, before they are checked.
#[derive(Debug, Default)]
pub struct ProjectFiles {
    /// The project file.
    pub config: Option<Vec<u8>>,
    /// The project's rules.
    pub rules: Files,
}

impl ProjectFiles {
    /// Reads them from the working folder.
    pub fn from_folder(root: &Path) -> Result<Self, EngineError> {
        let path = root.join(FILE);
        let mut config = read_optional(&path)?;
        let folder = root.join(RULES);
        let mut rules = Files::default();
        if folder.exists() && leads_out(&folder, root)? {
            let why = "it is a link that leads out of the project";
            rules.refused.push((RULES.to_owned(), why.to_owned()));
        } else {
            rules = read_documents(&folder, Some(root))?;
        }
        if config.is_some() && leads_out(&path, root)? {
            let why = "it is a link that leads out of the project";
            rules.refused.push((FILE.to_owned(), why.to_owned()));
            config = None;
        }
        // The same names as on the trunk, for the text and for `check`.
        let short = |name: &mut String| {
            let rest = Path::new(name.as_str()).strip_prefix(root);
            if let Some(rest) = rest.ok().and_then(Path::to_str) {
                *name = rest.to_owned();
            }
        };
        rules.documents.iter_mut().for_each(|(name, _)| short(name));
        rules.refused.iter_mut().for_each(|(name, _)| short(name));
        Ok(Self { config, rules })
    }
}

/// What a project has of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    /// The project file.
    pub file: ProjectFile,
    /// The project layer, with the faults of the project file too.
    pub layer: Layer,
}

impl Project {
    /// Checks the files.
    pub fn read(files: ProjectFiles, checker: &mut Checker) -> Self {
        let mut layer = Layer::read(PROJECT, files.rules, checker);
        let parsed = files.config.map_or_else(
            || Ok(ProjectFile::default()),
            |content| ProjectFile::parse(&content),
        );
        let file = parsed.unwrap_or_else(|faults| {
            layer.faults.extend(faults.into_iter().map(|message| Fault {
                layer: PROJECT.to_owned(),
                file: FILE.to_owned(),
                message,
            }));
            ProjectFile::default()
        });
        Self { file, layer }
    }
}
