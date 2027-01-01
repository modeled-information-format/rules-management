//! Writing a file as a whole, and only where it belongs.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use crate::error::EngineError;
use crate::folder::link_fault;

/// Puts `content` in place of the file at `path`. A reader sees the old file or
/// the new one, and never a part. A file keeps its rights, and a new private file
/// is for its user alone.
pub fn replace(path: &Path, content: &[u8], is_private: bool) -> io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".rules-management");
    let new = path.with_file_name(name);
    // One can be left from a run that was stopped. A repository can also hold a link
    // with this name, so the file has to be new: then no link is followed.
    let _ = fs::remove_file(&new);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    if is_private {
        keep_private(&mut options);
    }
    let written = options
        .open(&new)
        .and_then(|mut file| {
            if let Ok(old) = fs::metadata(path) {
                file.set_permissions(old.permissions())?;
            }
            file.write_all(content)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&new, path));
    if written.is_err() {
        // It may not be there, and the first failure is the one to report.
        let _ = fs::remove_file(&new);
    }
    written
}

/// Makes a new file one for its user alone.
#[cfg(unix)]
pub fn keep_private(options: &mut OpenOptions) {
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
}

/// On Windows, the folder decides who can read a file.
#[cfg(not(unix))]
pub const fn keep_private(_: &mut OpenOptions) {}

/// Writes a file of the project at `path`, which is below `root`. Refuses a path
/// that a link leads out of the project.
pub fn in_project(root: &Path, path: &Path, content: &[u8]) -> Result<(), EngineError> {
    stays_in(root, path)?;
    save(path, content, false)
}

/// Refuses a path that a link leads out of the project.
pub fn stays_in(root: &Path, path: &Path) -> Result<(), EngineError> {
    let above = path.ancestors().take_while(|one| *one != root);
    for one in above {
        if let Some(why) = link_fault(one, Some(root))? {
            let faults = vec![format!("'{}': {why}", one.display())];
            return Err(EngineError::ChangeRefused { faults });
        }
    }
    Ok(())
}

/// Writes a file of the user at `path`. A link to a file stays, and the file
/// that it leads to changes.
pub fn for_user(path: &Path, content: &[u8]) -> Result<(), EngineError> {
    if fs::symlink_metadata(path).is_err() {
        return save(path, content, true);
    }
    let real = fs::canonicalize(path).map_err(|source| EngineError::Save {
        path: path.display().to_string(),
        source,
    })?;
    save(&real, content, true)
}

fn save(path: &Path, content: &[u8], is_private: bool) -> Result<(), EngineError> {
    let folder = path.parent().unwrap_or(path);
    let written = make(folder, is_private).and_then(|()| replace(path, content, is_private));
    written.map_err(|source| EngineError::Save {
        path: path.display().to_string(),
        source,
    })
}

/// Makes a folder and those above it. A private one is for its user alone.
#[cfg(unix)]
pub fn make(folder: &Path, is_private: bool) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    if is_private {
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    }
    builder.recursive(true).create(folder)
}

/// Makes a folder and those above it.
#[cfg(not(unix))]
pub fn make(folder: &Path, _: bool) -> io::Result<()> {
    fs::create_dir_all(folder)
}
