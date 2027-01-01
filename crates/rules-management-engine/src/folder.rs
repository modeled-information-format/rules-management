//! Rule files in a folder.

use std::collections::BTreeSet;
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

/// Whether a file or folder is hidden. `path` is below the rules folder.
pub fn is_hidden(path: &Path) -> bool {
    let mut names = path.iter();
    names.any(|name| name.to_string_lossy().starts_with('.'))
}

/// Whether the name is that of a document. Others are left alone.
pub fn is_document(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|one| one.eq_ignore_ascii_case("md"))
}

/// Whether the error says that there is nothing at a path. A path below a file
/// is one that is not there.
fn is_absent(source: &std::io::Error) -> bool {
    matches!(
        source.kind(),
        ErrorKind::NotFound | ErrorKind::NotADirectory
    )
}

/// The file at `path`, or nothing if there is none.
pub fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, EngineError> {
    match fs::read(path) {
        Ok(content) => Ok(Some(content)),
        Err(source) if is_absent(&source) => Ok(None),
        Err(source) => Err(unreadable(path, source)),
    }
}

/// What is wrong with a link at `path`, or above it: it leads to nothing, or out
/// of the folder `inside`. Nothing if there is no file at all.
pub fn link_fault(path: &Path, inside: Option<&Path>) -> Result<Option<&'static str>, EngineError> {
    let Ok(about) = fs::symlink_metadata(path) else {
        return Ok(None);
    };
    let real = match fs::canonicalize(path) {
        Err(_) if about.is_symlink() => {
            return Ok(Some("it is a link to something that is not there"));
        },
        other => other.map_err(|source| unreadable(path, source))?,
    };
    let Some(root) = inside else {
        return Ok(None);
    };
    let root = fs::canonicalize(root).map_err(|source| unreadable(root, source))?;
    let is_out = !real.starts_with(root);
    Ok(is_out.then_some("it is a link that leads out of the project"))
}

/// Every document in `folder` and the folders in it, without hidden ones. None if
/// there is no such folder. With `inside`, a link that leads out of that folder
/// is refused.
pub fn read_documents(folder: &Path, inside: Option<&Path>) -> Result<Files, EngineError> {
    let mut files = Files::default();
    // A link can lead back to a folder that was read already.
    let mut seen: BTreeSet<PathBuf> = fs::canonicalize(folder).into_iter().collect();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for path in list(&next, next == folder)? {
            if is_hidden(path.strip_prefix(folder).unwrap_or(&path)) {
                continue;
            }
            let found = files.take(&path, inside)?;
            folders.extend(found.filter(|_| {
                let real = fs::canonicalize(&path);
                real.is_ok_and(|real| seen.insert(real))
            }));
        }
    }
    files.documents.sort();
    files.refused.sort();
    Ok(files)
}

impl Files {
    /// Takes the document at `path`, or gives the folder that it is.
    fn take(&mut self, path: &Path, inside: Option<&Path>) -> Result<Option<PathBuf>, EngineError> {
        let name = path.display().to_string();
        let is_folder = path.is_dir();
        let fault = link_fault(path, inside)?;
        match fault {
            Some(why) if is_folder || is_document(path) || !path.exists() => {
                self.refused.push((name, why.to_owned()));
            },
            None if is_folder => return Ok(Some(path.to_owned())),
            None if is_document(path) => {
                let content = fs::read(path).map_err(|source| unreadable(path, source))?;
                self.documents.push((name, content));
            },
            _ => {},
        }
        Ok(None)
    }
}

/// The paths in `folder`, in order.
fn list(folder: &Path, may_be_missing: bool) -> Result<Vec<PathBuf>, EngineError> {
    let entries = match fs::read_dir(folder) {
        Err(source) if may_be_missing && is_absent(&source) => return Ok(Vec::new()),
        other => other.map_err(|source| unreadable(folder, source))?,
    };
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    let mut paths: Vec<PathBuf> = paths
        .collect::<Result<_, _>>()
        .map_err(|source| unreadable(folder, source))?;
    paths.sort();
    Ok(paths)
}
