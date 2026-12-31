//! Rule files in a folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::EngineError;

/// The files of one layer, before they are checked.
#[derive(Debug, Default)]
pub struct Files {
    /// The path and the content of each document, by path.
    pub documents: Vec<(String, Vec<u8>)>,
    /// The path of each file that may not be read, and why.
    pub refused: Vec<(String, String)>,
}

/// The error for a path that cannot be read.
pub fn unreadable(path: &Path, source: std::io::Error) -> EngineError {
    EngineError::Read {
        path: path.display().to_string(),
        source,
    }
}

/// Whether the name is that of a document. Others, such as `.DS_Store`, are left
/// alone.
pub fn is_document(name: &str) -> bool {
    let file = name.rsplit('/').next().unwrap_or(name);
    let extension = Path::new(file).extension();
    !file.starts_with('.') && extension.is_some_and(|one| one.eq_ignore_ascii_case("md"))
}

/// The file at `path`, or nothing if there is none.
pub fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, EngineError> {
    match fs::read(path) {
        Ok(content) => Ok(Some(content)),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(unreadable(path, source)),
    }
}

/// Whether `path` leads out of `root`, through a link.
pub fn leads_out(path: &Path, root: &Path) -> Result<bool, EngineError> {
    let real = |one: &Path| fs::canonicalize(one).map_err(|source| unreadable(one, source));
    Ok(!real(path)?.starts_with(real(root)?))
}

/// Every document in `folder` and the folders in it. None if there is no such
/// folder. With `inside`, a link that leads out of that folder is refused.
pub fn read_documents(folder: &Path, inside: Option<&Path>) -> Result<Files, EngineError> {
    let mut files = Files::default();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for path in list(&next, next == folder)? {
            let is_out = inside.map_or(Ok(false), |root| leads_out(&path, root))?;
            let name = path.display().to_string();
            if is_out {
                let why = "it is a link that leads out of the project".to_owned();
                files.refused.push((name, why));
            } else if path.is_dir() {
                folders.push(path);
            } else if is_document(&name) {
                let content = fs::read(&path).map_err(|source| unreadable(&path, source))?;
                files.documents.push((name, content));
            }
        }
    }
    files.documents.sort();
    files.refused.sort();
    Ok(files)
}

fn list(folder: &Path, may_be_missing: bool) -> Result<Vec<PathBuf>, EngineError> {
    let entries = match fs::read_dir(folder) {
        Err(source) if may_be_missing && source.kind() == ErrorKind::NotFound => {
            return Ok(Vec::new());
        },
        other => other.map_err(|source| unreadable(folder, source))?,
    };
    entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|source| unreadable(folder, source))
}
