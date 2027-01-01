//! The project file and the project layer, from one place.

use std::path::Path;

use crate::checker::Checker;
use crate::config::ProjectFile;
use crate::error::EngineError;
use crate::folder::{Files, link_fault, read_documents, read_optional};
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
        let mut files = Self::default();
        let (path, folder) = (root.join(FILE), root.join(RULES));
        match link_fault(&path, Some(root))? {
            Some(why) => files.rules.refused.push((FILE.to_owned(), why.to_owned())),
            None => files.config = read_optional(&path)?,
        }
        if let Some(why) = link_fault(&folder, Some(root))? {
            files.rules.refused.push((RULES.to_owned(), why.to_owned()));
            return Ok(files);
        }
        let mut rules = read_documents(&folder, Some(root))?;
        // The same names as on the trunk, for the text and for `check`.
        let short = |name: &mut String| {
            if let Ok(rest) = Path::new(name.as_str()).strip_prefix(root) {
                let parts: Vec<_> = rest.iter().map(|one| one.to_string_lossy()).collect();
                *name = parts.join("/");
            }
        };
        rules.documents.iter_mut().for_each(|(name, _)| short(name));
        rules.refused.iter_mut().for_each(|(name, _)| short(name));
        files.rules.documents = rules.documents;
        files.rules.refused.append(&mut rules.refused);
        Ok(files)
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
