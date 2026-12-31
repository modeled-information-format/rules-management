//! The project's files on the trunk and in a new commit, read with the installed
//! `git`, and the trailer in a message.
//!
//! Only commands that read are used. They run no hook, no filter and no
//! program that the configuration of a repository names, and they do not fetch.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::error::EngineError;
use crate::folder::{is_document, is_hidden};
use crate::project::{FILE, FOLDER, ProjectFiles, RULES};

/// The folder above this program's own in a project.
const CONFIG: &str = ".config";

/// The commit that the project's files come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// The branch, such as `origin/main`.
    pub branch: String,
    /// The full ID.
    pub id: String,
    /// The day of the commit.
    pub date: String,
}

/// What was found on the trunk.
#[derive(Debug)]
pub enum Trunk {
    /// The project's files.
    Found(Commit, ProjectFiles),
    /// There is nothing to read, and why.
    Absent(String),
}

struct Git<'a> {
    folder: &'a Path,
}

fn failed(message: impl Into<String>) -> EngineError {
    EngineError::Git {
        message: message.into(),
    }
}

impl Git<'_> {
    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.args(["-c", "core.fsmonitor=false", "-C"]);
        command.arg(self.folder).args(arguments);
        // A Git hook sets these for its own repository.
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_PREFIX",
        ] {
            command.env_remove(name);
        }
        command
            .env("LC_ALL", "C")
            // A partial clone would fetch a missing object. No transport is allowed,
            // also for a Git that does not know the second variable.
            .env("GIT_ALLOW_PROTOCOL", "none")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null());
        command
    }

    fn output(&self, arguments: &[&str]) -> Result<Output, EngineError> {
        let output = self.command(arguments).output();
        output.map_err(|source| not_started(&source))
    }

    /// What the command prints. It has to succeed.
    fn text(&self, arguments: &[&str]) -> Result<String, EngineError> {
        let output = self.output(arguments)?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
        }
        Err(failed(said(&output)))
    }

    /// The full name of the trunk, and its commit. Only a branch counts, because a
    /// tag with the same name would win over it.
    fn trunk(&self, named: Option<&str>) -> Result<Option<(String, String)>, EngineError> {
        let name = named.unwrap_or("origin/HEAD");
        let is_full = ["refs/remotes/", "refs/heads/"]
            .iter()
            .any(|one| name.starts_with(one));
        let candidates = match named {
            _ if is_full => vec![name.to_owned()],
            Some(_) => vec![format!("refs/remotes/{name}"), format!("refs/heads/{name}")],
            None => vec![format!("refs/remotes/{name}")],
        };
        for reference in candidates {
            let commit = format!("{reference}^{{commit}}");
            let found = self.output(&["rev-parse", "--verify", "--quiet", &commit])?;
            if found.status.success() {
                let id = String::from_utf8_lossy(&found.stdout).trim().to_owned();
                return Ok(Some((reference, id)));
            }
        }
        Ok(None)
    }

    /// The content of each object, in the order of `ids`.
    fn objects(&self, ids: &[String]) -> Result<Vec<Vec<u8>>, EngineError> {
        let asked = ids.join("\n") + "\n";
        let found = answer(self.command(&["cat-file", "--batch"]), asked.as_bytes())?;
        let mut rest = found.as_slice();
        ids.iter()
            .map(|id| next_object(&mut rest).ok_or_else(|| failed(format!("no object '{id}'"))))
            .collect()
    }
}

/// What the command prints when it gets `input`. It has to succeed.
fn answer(mut command: Command, input: &[u8]) -> Result<Vec<u8>, EngineError> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| not_started(&source))?;
    let pipe = child.stdin.take();
    // Written beside the reading, because either pipe can fill up.
    let output = std::thread::scope(|scope| {
        scope.spawn(move || pipe.map(|mut pipe| pipe.write_all(input)));
        child.wait_with_output()
    });
    let output = output.map_err(|source| failed(source.to_string()))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(failed(said(&output)))
}

fn not_started(source: &std::io::Error) -> EngineError {
    if source.kind() == ErrorKind::NotFound {
        return failed("the program 'git' is not installed");
    }
    failed(source.to_string())
}

fn said(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    text.trim().replace('\n', " ")
}

/// Takes one object from the output of `cat-file --batch`:
/// `<id> blob <size>`, a line end, the content, and a line end.
fn next_object(rest: &mut &[u8]) -> Option<Vec<u8>> {
    let end = rest.iter().position(|byte| *byte == b'\n')?;
    let header = std::str::from_utf8(rest.get(..end)?).ok()?;
    let size: usize = header.rsplit_once(" blob ")?.1.parse().ok()?;
    let start = end + 1;
    let content = rest.get(start..start + size)?.to_vec();
    *rest = rest.get(start + size + 1..)?;
    Some(content)
}

/// Reads the project's files from the trunk of the repository that `root` is in.
/// The trunk is `named`, else the branch of `origin/HEAD`.
pub fn read_trunk(root: &Path, named: Option<&str>) -> Result<Trunk, EngineError> {
    let git = Git { folder: root };
    let inside = git.output(&["rev-parse", "--git-dir"])?;
    if !inside.status.success() {
        let why = said(&inside);
        // Other words tell of a repository that is damaged.
        if why.contains("not a git repository (or any") {
            let why = "the project is not a Git repository";
            return Ok(Trunk::Absent(why.to_owned()));
        }
        return Err(failed(why));
    }
    let Some((reference, id)) = git.trunk(named)? else {
        let wanted = named.unwrap_or("origin/HEAD");
        let why = format!("this clone has no branch `{wanted}` with a commit");
        return Ok(Trunk::Absent(why));
    };
    let branch = match named {
        Some(name) => name.to_owned(),
        None => git.text(&["rev-parse", "--abbrev-ref", &reference])?,
    };
    let listed = git.text(&["ls-tree", "-r", "-z", &id, "--", CONFIG])?;
    let files = match read_files(&git, &listed)? {
        Ok(files) => files,
        Err(why) => return Ok(Trunk::Absent(format!("`{branch}` {why}"))),
    };
    let is_refused = files.rules.refused.iter().any(|(path, _)| path == FILE);
    if files.config.is_none() && !is_refused {
        return Ok(Trunk::Absent(format!("`{branch}` has no project file")));
    }
    let date = git.text(&["rev-list", "-1", "--no-commit-header", "--format=%cs", &id])?;
    Ok(Trunk::Found(Commit { branch, id, date }, files))
}

/// Reads what `ls-tree -z` listed: `<mode> <type> <id>`, a tab, and the path.
/// Else, why they cannot be read.
fn read_files(
    git: &Git<'_>,
    listed: &str,
) -> Result<Result<ProjectFiles, &'static str>, EngineError> {
    let mut files = ProjectFiles::default();
    let mut wanted = Vec::new();
    for line in listed.split('\0') {
        let Some((about, path)) = line.split_once('\t') else {
            continue;
        };
        let mut about = about.split(' ');
        let is_file = about.next().is_some_and(|mode| mode.starts_with("100"));
        if !is_file && [CONFIG, FOLDER].contains(&path) {
            return Ok(Err(
                "has a link in place of the folder for the project file",
            ));
        }
        let in_rules = Path::new(path).strip_prefix(RULES).ok();
        let is_rule = in_rules.is_some_and(|one| !is_hidden(one) && (is_document(one) || !is_file));
        if path != FILE && !is_rule {
            continue;
        }
        match about.nth(1) {
            Some(id) if is_file => wanted.push((path.to_owned(), id.to_owned())),
            _ => {
                let why = "it is a link or a submodule, and not a file";
                files.rules.refused.push((path.to_owned(), why.to_owned()));
            },
        }
    }
    let (paths, ids): (Vec<String>, Vec<String>) = wanted.into_iter().unzip();
    for (path, content) in paths.into_iter().zip(git.objects(&ids)?) {
        if path == FILE {
            files.config = Some(content);
        } else {
            files.rules.documents.push((path, content));
        }
    }
    Ok(Ok(files))
}

/// The root of the repository that `folder` is in.
pub fn top_level(folder: &Path) -> Result<PathBuf, EngineError> {
    let top = Git { folder }.text(&["rev-parse", "--show-toplevel"])?;
    Ok(PathBuf::from(top))
}

/// The project's files in the index, which is what the next commit will have.
/// Nothing if there is a link in place of their folder.
pub fn read_index(root: &Path, index: Option<&Path>) -> Result<Option<ProjectFiles>, EngineError> {
    let git = Git { folder: root };
    let mut command = git.command(&["ls-files", "-s", "-z", "--", CONFIG]);
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    let listed = answer(command, b"")?;
    // `<mode> <id> <stage>`, where a tree has `<mode> <type> <id>`.
    let as_tree = |line: &str| {
        let (about, path) = line.split_once('\t')?;
        let mut about = about.split(' ');
        Some(format!("{} blob {}\t{path}", about.next()?, about.next()?))
    };
    let listed = String::from_utf8_lossy(&listed);
    let lines: Vec<String> = listed.split('\0').filter_map(as_tree).collect();
    Ok(read_files(&git, &lines.join("\0"))?.ok())
}

/// What starts a comment in a message.
pub fn comment(folder: &Path) -> Result<String, EngineError> {
    let names = ["config", "--get-regexp", r"^core\.comment(char|string)$"];
    let found = Git { folder }.output(&names)?;
    let found = String::from_utf8_lossy(&found.stdout);
    let last = found.lines().last().and_then(|line| line.split_once(' '));
    // With `auto`, Git takes this one unless the message has it.
    let set = last.map(|(_, value)| value).filter(|one| *one != "auto");
    Ok(set.unwrap_or("#").to_owned())
}

/// The file that the settings name as the start of each message.
pub fn template(folder: &Path) -> Result<Option<PathBuf>, EngineError> {
    let found = Git { folder }.output(&["config", "--type=path", "--get", "commit.template"])?;
    let path = String::from_utf8_lossy(&found.stdout).trim().to_owned();
    Ok((!path.is_empty()).then(|| folder.join(path)))
}

/// `message` with the trailer where Git expects it.
pub fn with_trailer(message: &[u8], comment: &str, trailer: &str) -> Result<Vec<u8>, EngineError> {
    let mut command = Command::new("git");
    command.args(["-c", &format!("core.commentChar={comment}")]);
    command.args(["interpret-trailers", "--no-divider", "--where", "end"]);
    command.args(["--if-exists", "replace", "--if-missing", "add"]);
    command.args(["--trailer", trailer]);
    // The settings of a user can name a program for a trailer. None is read.
    command
        .env("LC_ALL", "C")
        .env("GIT_DIR", "/dev/null")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_CONFIG_COUNT");
    answer(command, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_are_read_by_their_size() {
        let mut rest = &b"a1 blob 5\nx\ny\nz\nb2 blob 0\n\nc3 missing\n"[..];
        assert_eq!(next_object(&mut rest).unwrap(), b"x\ny\nz");
        assert_eq!(next_object(&mut rest).unwrap(), b"");
        assert_eq!(next_object(&mut rest), None);
    }
}
