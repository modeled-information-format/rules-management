//! The trailer that points from a commit to the rules that were in force.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use crate::assembly::{AssembledSet, Origin};
use crate::error::EngineError;
use crate::folder::unreadable;
use crate::git::MessageSettings;
use crate::layer::Layer;
use crate::write;

/// The name of the trailer.
pub const KEY: &str = "AI-Rules";
/// How each trailer of this program starts. Older ones have no digest.
const STARTS: [&[u8]; 2] = [b"AI-Rules: sha256:", b"AI-Rules: project@"];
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
    /// Whether the message went through an editor.
    pub is_edited: bool,
}

/// The log of the rules behind each trailer, and the time of a new line in it.
#[derive(Debug, Clone)]
pub struct AuditLog {
    /// The file.
    pub path: PathBuf,
    /// The time now.
    pub now: Timestamp,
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

/// The value of the trailer, with the digest of the set first. `user` is the name of the user's layer.
pub fn value(
    set: &AssembledSet,
    digest: &str,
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
    let mut parts = vec![digest.to_owned(), format!("project@{project}")];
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

/// A message as Git reads it.
pub struct Message<'a> {
    /// The text, with its comments.
    pub text: &'a [u8],
    /// The line with the scissors and what is below it, which Git drops.
    pub rest: &'a [u8],
    /// What starts a comment. Without it, each line is text.
    pub comment: Option<String>,
    /// Whether it went through an editor.
    pub is_edited: bool,
}

impl<'a> Message<'a> {
    /// Reads a message by the rules of Git. Without an editor, it keeps comments
    /// unless the settings say `strip`. After one, it takes them out unless the
    /// settings keep them.
    pub fn new(
        message: &'a [u8],
        is_edited: bool,
        settings: &MessageSettings,
    ) -> Result<Self, EngineError> {
        let is_auto = settings.comment.as_deref() == Some("auto");
        let start = if is_auto {
            guess(message)
        } else {
            Some(settings.comment.as_deref().unwrap_or("#").to_owned())
        };
        let (text, rest) = start
            .as_ref()
            .map_or((message, &b""[..]), |start| cut(message, start));
        // An editor that is set to `:` looks like none, but Git has written its
        // help then. The scissors count in any case: when Git reads trailers, it
        // ignores what is below them.
        let has_help = !rest.is_empty() || start.as_ref().is_some_and(|start| help(text, start));
        let cleanup = settings.cleanup.as_deref();
        if !is_edited && !has_help {
            // Git chooses a start that no line has, so `auto` finds no comment.
            let strips = cleanup == Some("strip") && !is_auto;
            return Ok(Self {
                text: message,
                rest: b"",
                comment: start.filter(|_| strips),
                is_edited: false,
            });
        }
        let comment = if matches!(cleanup, Some("whitespace" | "verbatim" | "scissors")) {
            None
        } else if start.is_none() {
            return Err(failed("it is not clear which lines are comments"));
        } else {
            start
        };
        Ok(Self {
            text,
            rest,
            comment,
            is_edited: true,
        })
    }

    /// Whether nobody wrote anything. A sign-off does not count, as for Git.
    pub fn is_empty(&self) -> bool {
        self.written(self.text).is_empty()
    }

    /// Whether `template` says the same.
    pub fn is_like(&self, template: &[u8]) -> bool {
        self.written(self.text) == self.written(template)
    }

    fn written(&self, text: &[u8]) -> Vec<u8> {
        let is_comment = |line: &[u8]| {
            let start = self.comment.as_ref();
            start.is_some_and(|start| line.starts_with(start.as_bytes()))
        };
        let written: Vec<&[u8]> = lines(text)
            .filter(|line| !is_comment(line) && !line.starts_with(b"Signed-off-by: "))
            .collect();
        written.join(&b'\n').trim_ascii().to_vec()
    }
}

fn lines(text: &[u8]) -> impl DoubleEndedIterator<Item = &[u8]> {
    text.split(|byte| *byte == b'\n')
}

/// Parts a message before the line with the scissors, which is a comment.
fn cut<'a>(message: &'a [u8], start: &str) -> (&'a [u8], &'a [u8]) {
    let is_cut = |line: &[u8]| line.strip_prefix(start.as_bytes()) == Some(SCISSORS);
    let whole = message.split_inclusive(|byte| *byte == b'\n');
    let before = whole.take_while(|line| !is_cut(line.strip_suffix(b"\n").unwrap_or(line)));
    let length = before.map(<[u8]>::len).sum();
    message.split_at_checked(length).unwrap_or((message, b""))
}

/// Whether the text ends with the help of Git: an empty line, and then comments,
/// one of which says nothing.
fn help(text: &[u8], start: &str) -> bool {
    let start = start.as_bytes();
    let mut has_bare = false;
    for line in lines(text.trim_ascii_end()).rev() {
        if !line.starts_with(start) {
            return has_bare && line.is_empty();
        }
        has_bare |= line == start;
    }
    false
}

/// The start of a comment that Git chose by itself: the first of these that no
/// line had. Nothing if that is not clear.
fn guess(message: &[u8]) -> Option<String> {
    let start = |line: &[u8]| {
        let first = char::from(*line.first()?);
        "#;@!$%^&|:".contains(first).then(|| first.to_string())
    };
    // The line of Git is below each one that the message quotes. In the changes,
    // no line starts like a comment and has the scissors.
    let is_cut = |line: &&[u8]| line.get(1..) == Some(SCISSORS);
    if let Some(found) = lines(message).rev().filter(is_cut).find_map(start) {
        return Some(found);
    }
    // The help of Git is at the end.
    let last = lines(message)
        .rev()
        .find(|line| !line.trim_ascii().is_empty());
    let found = last.and_then(start);
    let has_other = found.is_none() && lines(message).any(|line| start(line).is_some());
    (!has_other).then(|| found.unwrap_or_else(|| "#".to_owned()))
}

/// The message without the trailers that this program made. A squash can leave
/// several.
pub fn without_old(message: &[u8]) -> Vec<u8> {
    let lines = message.split_inclusive(|byte| *byte == b'\n');
    lines
        .filter(|line| !STARTS.iter().any(|start| line.starts_with(start)))
        .flatten()
        .copied()
        .collect()
}

/// Replaces the file in one step, so that a failure leaves it as it was.
pub fn replace(path: &Path, content: &[u8]) -> Result<(), EngineError> {
    write::replace(path, content, false)
        .map_err(|source| failed(format!("cannot write '{}': {source}", path.display())))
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
        let found = value(
            &set(Origin::Folder),
            "sha256:0",
            Pointer::This,
            &layers,
            "user",
        );
        assert_eq!(
            found.unwrap(),
            "sha256:0 project@this far@sha256:41ab near@sha256:77"
        );
    }

    #[test]
    fn a_layer_that_cannot_be_named_makes_no_trailer() {
        for wrong in [
            layer("far", None),
            layer("far\nSigned-off-by: x", Some("sha256:41ab")),
            layer("far", Some("sha256:41ab +personal")),
        ] {
            let found = value(
                &set(Origin::Folder),
                "sha256:0",
                Pointer::This,
                &[wrong],
                "user",
            );
            assert!(matches!(found, Err(EngineError::Trailer { .. })));
        }
    }

    fn is_empty(text: &str, is_edited: bool, comment: &str, cleanup: Option<&str>) -> Option<bool> {
        let settings = MessageSettings {
            comment: Some(comment.to_owned()),
            cleanup: cleanup.map(ToOwned::to_owned),
            template: None,
        };
        let message = Message::new(text.as_bytes(), is_edited, &settings);
        message.ok().map(|message| message.is_empty())
    }

    #[test]
    fn a_message_is_empty_when_git_says_so() {
        let changes = "\n; ------------------------ >8 ------------------------\n+a\n";
        for (text, is_edited, comment, cleanup, expected) in [
            ("\n# On\n", true, "#", None, Some(true)),
            ("\n# On\n", true, "#", Some("whitespace"), Some(false)),
            ("#1 fix", false, "#", None, Some(false)),
            ("\n# On\n#\n# a\n", false, "#", None, Some(true)),
            ("#1 fix\n#\n#2 fix", false, "#", None, Some(false)),
            ("#1 fix", false, "#", Some("strip"), Some(true)),
            ("#1 fix", false, "auto", Some("strip"), Some(false)),
            ("# title\n", true, ";", None, Some(false)),
            (changes, true, ";", None, Some(true)),
            (changes, true, "auto", Some("scissors"), Some(true)),
            ("\nSigned-off-by: a\n", true, "#", None, Some(true)),
            ("\n; On\n", true, "auto", None, Some(true)),
            ("#1\n\n; On\n", true, "auto", None, Some(false)),
            ("fix\n", true, "auto", None, Some(false)),
            ("; On\n\nfix\n", true, "auto", None, None),
            ("; one\n\nfix\n", false, "auto", None, Some(false)),
        ] {
            let found = is_empty(text, is_edited, comment, cleanup);
            assert_eq!(
                found, expected,
                "{text:?} {is_edited} {comment} {cleanup:?}"
            );
        }
    }
}
