//! The digest of a set, and the log that says which rules are behind it.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use jiff::Timestamp;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::assembly::AssembledSet;
use crate::write::{keep_private, make};

/// How a digest starts.
pub const START: &str = "sha256:";

/// The SHA-256 of a text in lower-case hexadecimal digits.
fn hex(content: &[u8]) -> String {
    let digits = Sha256::digest(content);
    digits.iter().fold(String::new(), |mut text, byte| {
        for half in [byte >> 4, byte & 0x0f] {
            text.extend(char::from_digit(half.into(), 16));
        }
        text
    })
}

/// The digest of a document. Git may change its line ends, which are no change.
pub fn of_document(content: &[u8]) -> String {
    let mut text = Vec::with_capacity(content.len());
    for (at, byte) in content.iter().enumerate() {
        if *byte != b'\r' || content.get(at + 1) != Some(&b'\n') {
            text.push(*byte);
        }
    }
    hex(&text)
}

/// The digest of every rule and preference in force, from every layer. It is the
/// SHA-256 of one line for each, in the order of their IDs: the digest of its
/// document, two spaces, its layer, a slash and its ID.
pub fn of_set(set: &AssembledSet) -> String {
    let mut lines: Vec<(String, String)> = Vec::new();
    for one in &set.selected {
        let id = one.entry.id.to_string();
        let line = format!("{}  {}/{id}\n", one.entry.digest, one.layer);
        lines.push((id, line));
    }
    lines.sort();
    let text: String = lines.into_iter().map(|(_, line)| line).collect();
    format!("{START}{}", hex(text.as_bytes()))
}

#[derive(Serialize)]
struct Rule {
    id: String,
    layer: String,
    digest: String,
}

/// One line of the log.
#[derive(Serialize)]
#[serde(tag = "record", rename_all = "snake_case")]
enum Line<'a> {
    /// A digest was set in a commit message.
    Trailer {
        at: String,
        digest: &'a str,
        trailer: &'a str,
        project: Option<String>,
        rules: Vec<Rule>,
    },
    /// The commit with that message was made.
    Commit {
        at: String,
        digest: &'a str,
        trailer: &'a str,
        commit: &'a str,
    },
}

/// Records which rules are behind a digest.
pub fn trailer(
    log: &Path,
    now: Timestamp,
    set: &AssembledSet,
    digest: &str,
    value: &str,
    project: Option<&Path>,
) -> io::Result<()> {
    let rules = set.selected.iter().map(|one| Rule {
        id: one.entry.id.to_string(),
        layer: one.layer.clone(),
        digest: format!("{START}{}", one.entry.digest),
    });
    let line = Line::Trailer {
        at: now.to_string(),
        digest,
        trailer: value,
        project: project.map(|path| path.display().to_string()),
        rules: rules.collect(),
    };
    append(log, &line)
}

/// Records the commit that got a trailer.
pub fn commit(log: &Path, now: Timestamp, value: &str, commit: &str) -> io::Result<()> {
    let digest = value.split(' ').next().unwrap_or_default();
    let line = Line::Commit {
        at: now.to_string(),
        digest,
        trailer: value,
        commit,
    };
    append(log, &line)
}

/// Adds a line, and makes sure that it is kept.
fn append(log: &Path, line: &Line<'_>) -> io::Result<()> {
    make(log.parent().unwrap_or(log), true)?;
    let mut options = OpenOptions::new();
    options.append(true).create(true).read(true);
    keep_private(&mut options);
    let mut file = options.open(log)?;
    let start = if is_torn(&mut file)? { "\n" } else { "" };
    let line = serde_json::to_string(line)?;
    // One write, so that two commits at the same time do not mix their lines.
    file.write_all(format!("{start}{line}\n").as_bytes())?;
    file.sync_data()
}

/// Whether an earlier write stopped in the middle of a line.
fn is_torn(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(false);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last != *b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_digest_is_that_of_the_text_with_plain_line_ends() {
        let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(of_document(b"abc"), known);
        assert_eq!(of_document(b"a\r\nb\r\n"), of_document(b"a\nb\n"));
        assert_ne!(of_document(b"a\rb"), of_document(b"ab"));
    }
}
