//! Where the user's files and the project are.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::config::UserFile;
use crate::error::EngineError;

const TOOL: &str = "rules-management";

/// The folders from the environment. Nothing is created.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Folders {
    home: Option<PathBuf>,
    config: Option<PathBuf>,
    data: Option<PathBuf>,
    state: Option<PathBuf>,
    cache: Option<PathBuf>,
}

impl Folders {
    /// Reads `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and
    /// `XDG_CACHE_HOME` through `variable`. One that is empty or relative is ignored.
    pub fn new(variable: impl Fn(&str) -> Option<OsString>) -> Self {
        let folder = |name: &str| {
            let path = PathBuf::from(variable(name)?);
            path.is_absolute().then_some(path)
        };
        let home = folder("HOME").or_else(|| folder("USERPROFILE"));
        let in_home = |rest: &str| home.as_ref().map(|home| home.join(rest));
        Self {
            config: folder("XDG_CONFIG_HOME").or_else(|| in_home(".config")),
            data: folder("XDG_DATA_HOME").or_else(|| in_home(".local/share")),
            state: folder("XDG_STATE_HOME").or_else(|| in_home(".local/state")),
            cache: folder("XDG_CACHE_HOME").or_else(|| in_home(".cache")),
            home,
        }
    }

    /// The user's file, or nothing if no folder for it is known.
    #[must_use]
    pub fn user_file(&self) -> Option<PathBuf> {
        let config = self.config.as_ref()?;
        Some(config.join(TOOL).join("config.toml"))
    }

    /// Reads the user's file. One that is not there sets nothing.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or is not valid.
    pub fn read_user_file(&self) -> Result<UserFile, EngineError> {
        let path = self.user_file();
        path.map_or_else(
            || Ok(UserFile::default()),
            |path| UserFile::read(&path, self.home.as_deref()),
        )
    }

    /// The folder for the artifacts that were fetched.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::NoHome`] if neither variable is set.
    pub fn artifacts(&self) -> Result<PathBuf, EngineError> {
        let purpose = "the artifacts of organization layers";
        let cache = self.cache.as_ref().ok_or(EngineError::NoHome { purpose })?;
        Ok(cache.join(TOOL).join("artifacts"))
    }

    /// The folder of the user's rules.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::NoHome`] if neither variable is set.
    pub fn user_rules(&self) -> Result<PathBuf, EngineError> {
        let purpose = "the user's rules";
        let data = self.data.as_ref().ok_or(EngineError::NoHome { purpose })?;
        Ok(data.join(TOOL).join("rules"))
    }

    /// The log of the rules behind each trailer.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::NoHome`] if neither variable is set.
    pub fn audit_log(&self) -> Result<PathBuf, EngineError> {
        let purpose = "the audit log";
        let state = self.state.as_ref().ok_or(EngineError::NoHome { purpose })?;
        Ok(state.join(TOOL).join("audit.jsonl"))
    }

    /// Whether `folder` can be a project. The home folder cannot, and neither can
    /// another folder whose `.config` holds the user's own file.
    #[must_use]
    pub fn is_project(&self, folder: &Path) -> bool {
        let is_home = self.home.as_deref().is_some_and(|home| same(folder, home));
        let own = self.config.as_ref().map(|config| config.join(TOOL));
        let in_folder = folder.join(".config").join(TOOL);
        !is_home && !own.is_some_and(|own| same(&in_folder, &own))
    }

    /// The project that `folder` is in: the nearest folder upward, below the home
    /// folder, with a project file or a `.git`, else `folder` itself.
    #[must_use]
    pub fn project_of(&self, folder: &Path) -> Option<PathBuf> {
        let is_root =
            |one: &&Path| one.join(".git").exists() || one.join(".config").join(TOOL).is_dir();
        let mut below_home = folder.ancestors().take_while(|one| self.is_project(one));
        let root = below_home.find(is_root).unwrap_or(folder);
        self.is_project(root).then(|| root.to_owned())
    }
}

fn same(one: &Path, other: &Path) -> bool {
    match (one.canonicalize(), other.canonicalize()) {
        (Ok(one), Ok(other)) => one == other,
        _ => one == other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders(pairs: &[(&str, &str)]) -> Folders {
        Folders::new(|name| {
            let found = pairs.iter().find(|(key, _)| *key == name)?;
            Some(found.1.into())
        })
    }

    #[test]
    fn a_variable_that_is_empty_or_relative_is_ignored() {
        let found = folders(&[
            ("HOME", "/home/ana"),
            ("XDG_CONFIG_HOME", ""),
            ("XDG_DATA_HOME", "data"),
        ]);
        let file = PathBuf::from("/home/ana/.config/rules-management/config.toml");
        assert_eq!(found.user_file(), Some(file));
        let rules = PathBuf::from("/home/ana/.local/share/rules-management/rules");
        assert_eq!(found.user_rules().unwrap(), rules);
        let log = PathBuf::from("/home/ana/.local/state/rules-management/audit.jsonl");
        assert_eq!(found.audit_log().unwrap(), log);
    }

    #[test]
    fn an_xdg_variable_needs_no_home_folder() {
        let found = folders(&[("XDG_DATA_HOME", "/data")]);
        let rules = PathBuf::from("/data/rules-management/rules");
        assert_eq!(found.user_rules().unwrap(), rules);
        assert_eq!(found.user_file(), None);
        assert!(folders(&[]).user_rules().is_err());
    }

    #[test]
    fn the_home_folder_is_no_project() {
        let found = folders(&[("HOME", "/home/ana")]);
        assert_eq!(found.project_of(Path::new("/home/ana")), None);
        let below = PathBuf::from("/home/ana/work");
        assert_eq!(found.project_of(&below), Some(below));
    }

    #[test]
    fn a_folder_with_the_users_own_file_is_no_project() {
        let found = folders(&[
            ("HOME", "/home/ana"),
            ("XDG_CONFIG_HOME", "/data/ana/.config"),
        ]);
        assert!(!found.is_project(Path::new("/data/ana")));
        let notes = PathBuf::from("/data/ana/notes");
        assert_eq!(found.project_of(&notes), Some(notes));
    }
}
