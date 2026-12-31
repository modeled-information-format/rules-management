//! The trailer that points from a commit to the rules that were in force.

use std::fs;
use std::path::{Path, PathBuf};

use crate::assembly::{AssembledSet, Origin};
use crate::error::EngineError;
use crate::folder::unreadable;
use crate::layer::Layer;

/// The name of the trailer.
pub const KEY: &str = "AI-Rules";
/// How each trailer of this program starts.
const START: &[u8] = b"AI-Rules: project@";
/// The end of the line under which Git shows the changes in an editor.
const SCISSORS: &[u8] = b" ------------------------ >8 ------------------------";

/// A commit that is being made.
#[derive(Debug, Clone)]
pub struct NewCommit {
    /// The file with its message.
    pub message: PathBuf,
    /// The index it is made from, if it is not the one of the repository.
    /// A relative path starts at the root of the repository, as for Git.
    pub index: Option<PathBuf>,
    /// A folder in the repository.
    pub folder: PathBuf,
}

/// Where the project's own rules can be read again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    /// In the commit that is being made.
    This,
    /// Nowhere: they are not the ones in that commit.
    Modified,
    /// There are none.
    None,
}

pub fn failed(message: impl Into<String>) -> EngineError {
    EngineError::Trailer {
        message: message.into(),
    }
}

/// The value of the trailer. `user` is the name of the user's layer.
pub fn value(
    set: &AssembledSet,
    pointer: Pointer,
    organization: &[Layer],
    user: &str,
) -> Result<String, EngineError> {
    let project = match (&set.origin, pointer) {
        (Origin::Trunk { commit, .. }, _) => commit,
        (_, Pointer::This) => "this",
        (_, Pointer::Modified) => "modified",
        (_, Pointer::None) => "none",
    };
    let mut parts = vec![format!("project@{project}")];
    for layer in organization {
        let name = &layer.name;
        let Some(digest) = &layer.digest else {
            return Err(failed(format!("the layer '{name}' has no digest")));
        };
        let part = format!("{name}@{digest}");
        // A space or a line end would look like the start of another part.
        if part.contains(|one: char| one.is_whitespace() || one.is_control()) {
            return Err(failed(format!(
                "the layer '{name}' has a space in its name or digest"
            )));
        }
        parts.push(part);
    }
    if set.selected.iter().any(|one| one.layer == user) {
        parts.push("+personal".to_owned());
    }
    Ok(parts.join(" "))
}

/// What Git keeps of a message that was edited: no comments, and nothing below
/// the line with the scissors.
pub fn kept(message: &[u8], comment: &str) -> Vec<u8> {
    let lines = message.split(|byte| *byte == b'\n');
    let lines = lines.take_while(|line| !line.ends_with(SCISSORS));
    let lines: Vec<&[u8]> = lines
        .filter(|line| !line.starts_with(comment.as_bytes()))
        .collect();
    lines.join(&b'\n').trim_ascii().to_vec()
}

/// The message without the trailers that this program made. A squash can leave
/// several.
pub fn without_old(message: &[u8]) -> Vec<u8> {
    let lines = message.split_inclusive(|byte| *byte == b'\n');
    lines
        .filter(|line| !line.starts_with(START))
        .flatten()
        .copied()
        .collect()
}

/// Replaces the file in one step, so that a failure leaves it as it was.
pub fn replace(path: &Path, content: &[u8]) -> Result<(), EngineError> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".rules-management");
    let new = path.with_file_name(name);
    let written = fs::write(&new, content).and_then(|()| fs::rename(&new, path));
    written.map_err(|source| {
        // It may not be there, and the first failure is the one to report.
        let _ = fs::remove_file(&new);
        failed(format!("cannot write '{}': {source}", path.display()))
    })
}

pub fn read(path: &Path) -> Result<Vec<u8>, EngineError> {
    fs::read(path).map_err(|source| unreadable(path, source))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(origin: Origin) -> AssembledSet {
        AssembledSet {
            selected: Vec::new(),
            undecided: Vec::new(),
            notes: Vec::new(),
            pending: Vec::new(),
            origin,
        }
    }

    fn layer(name: &str, digest: Option<&str>) -> Layer {
        Layer {
            name: name.to_owned(),
            digest: digest.map(ToOwned::to_owned),
            ..Layer::default()
        }
    }

    #[test]
    fn each_organization_layer_is_named_with_its_digest() {
        let layers = [
            layer("far", Some("sha256:41ab")),
            layer("near", Some("sha256:77")),
        ];
        let found = value(&set(Origin::Folder), Pointer::This, &layers, "user").unwrap();
        assert_eq!(found, "project@this far@sha256:41ab near@sha256:77");
    }

    #[test]
    fn a_layer_that_cannot_be_named_makes_no_trailer() {
        for wrong in [
            layer("far", None),
            layer("far\nSigned-off-by: x", Some("sha256:41ab")),
            layer("far", Some("sha256:41ab +personal")),
        ] {
            let found = value(&set(Origin::Folder), Pointer::This, &[wrong], "user");
            assert!(matches!(found, Err(EngineError::Trailer { .. })));
        }
    }

    #[test]
    fn comments_and_the_changes_are_no_message() {
        let text =
            b"\n# On branch main\n# ------------------------ >8 ------------------------\n+a\n";
        assert_eq!(kept(text, "#"), b"");
        assert_eq!(kept(b"; note\n# title\n", ";"), b"# title");
    }
}
