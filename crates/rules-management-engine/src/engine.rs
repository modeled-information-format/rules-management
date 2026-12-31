//! Reading every source and assembling the set.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use crate::assembly::{AssembledSet, Origin, assemble};
use crate::checker::Checker;
use crate::config::GitSettings;
use crate::error::EngineError;
use crate::folder::read_documents;
use crate::git::{self, Trunk, read_trunk};
use crate::layer::{Fault, Layer};
use crate::pending::changes;
use crate::project::{PROJECT, Project, ProjectFiles};
use crate::scale;
use crate::trailer::{self, Message, NewCommit, Pointer};

/// The name of the user's layer.
const USER: &str = "user";

/// Where the rules come from.
#[derive(Debug, Clone, Default)]
pub struct Sources {
    /// The organization layers, farthest first.
    pub organization: Vec<Layer>,
    /// The folder of the user's rules.
    pub user_rules: PathBuf,
    /// The root of the project, if there is one.
    pub project: Option<PathBuf>,
    /// The switches.
    pub git: GitSettings,
}

/// Which of the project's files decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Those that are in force.
    InForce,
    /// Those in the working folder.
    Working,
}

/// The project's files that decide, and those that would after a merge.
struct Read {
    project: Project,
    origin: Origin,
    working: Option<Project>,
}

/// Loads, checks and assembles.
#[derive(Debug)]
pub struct Engine {
    checker: Checker,
}

impl Engine {
    /// Prepares the engine.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Ontology`] if the ontology in the program cannot
    /// be used.
    pub fn new() -> Result<Self, EngineError> {
        let checker = Checker::new()?;
        Ok(Self { checker })
    }

    /// Reads an organization layer from a folder. The faults of its files are in
    /// the layer.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::LayerName`] if the name belongs to another layer,
    /// and [`EngineError::Read`] if the folder cannot be read.
    pub fn organization_layer(&mut self, name: &str, folder: &Path) -> Result<Layer, EngineError> {
        if [USER, PROJECT].contains(&name) {
            let name = name.to_owned();
            return Err(EngineError::LayerName { name });
        }
        // An organization layer that is gone must not look like an empty one.
        std::fs::read_dir(folder).map_err(|source| crate::folder::unreadable(folder, source))?;
        let files = read_documents(folder, None)?;
        Ok(Layer::read(name, files, &mut self.checker))
    }

    /// Every fault of every layer and of the project file, on the trunk and in
    /// the working folder.
    ///
    /// # Errors
    ///
    /// Returns an error if a source cannot be read at all.
    pub fn check(&mut self, sources: &Sources) -> Result<Vec<Fault>, EngineError> {
        let shared = self.shared(sources)?;
        let read = self.project(sources, View::InForce)?;
        let mut faults = on_trunk(all_faults(&shared, &read.project), &read.origin);
        let working = read.working.iter();
        for fault in working.flat_map(|one| all_faults(&shared, one)) {
            if !faults.contains(&fault) {
                faults.push(fault);
            }
        }
        Ok(faults)
    }

    /// The set for the project.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Refused`] with every fault if a document or the
    /// project file has one, and another error if a source cannot be read.
    pub fn assemble(
        &mut self,
        sources: &Sources,
        view: View,
        today: Date,
    ) -> Result<AssembledSet, EngineError> {
        let shared = self.shared(sources)?;
        let read = self.project(sources, view)?;
        let faults = on_trunk(all_faults(&shared, &read.project), &read.origin);
        if !faults.is_empty() {
            return Err(EngineError::Refused { faults });
        }
        let mut set = assemble(&shared, &read.project, today);
        set.origin = read.origin;
        match read.working {
            Some(working) if all_faults(&shared, &working).is_empty() => {
                set.pending = changes(&read.project, &working);
            },
            Some(_) => set.notes.push(
                "The project's files in the working folder have faults, so pending changes are \
                 not known. `rules-management check` lists them."
                    .to_owned(),
            ),
            None => {},
        }
        Ok(set)
    }

    /// Adds the trailer to the message of a commit that is being made. Does
    /// nothing if the trailer is off.
    ///
    /// # Errors
    ///
    /// Returns an error if the trailer cannot be made or written. The message is
    /// then as it was.
    pub fn record(
        &mut self,
        sources: &Sources,
        commit: &NewCommit,
        today: Date,
    ) -> Result<(), EngineError> {
        if !sources.git.trailer {
            return Ok(());
        }
        let folder = &commit.folder;
        let before = trailer::read(&commit.message)?;
        let settings = git::message_settings(folder)?;
        let without_old = trailer::without_old(&before);
        let message = Message::new(&without_old, commit.is_edited, &settings)?;
        // Git stops these two, and a trailer would make it go on.
        if message.is_empty() {
            return Err(trailer::failed("the message is empty"));
        }
        let template = settings.template.filter(|_| message.is_edited);
        let template = template.and_then(|path| std::fs::read(path).ok());
        if template.is_some_and(|text| message.is_like(&text)) {
            return Err(trailer::failed("the message is the unchanged template"));
        }
        let set = self.assemble(sources, View::InForce, today)?;
        let pointer = self.pointer(sources, commit, &set.origin)?;
        let value = trailer::value(&set, pointer, &sources.organization, USER)?;
        let line = format!("{}: {value}", trailer::KEY);
        let mut after = git::with_trailer(message.text, message.comment.as_deref(), &line)?;
        after.extend(message.rest);
        trailer::replace(&commit.message, &after)
    }

    /// Where the project's rules can be read again, if not on the trunk.
    fn pointer(
        &mut self,
        sources: &Sources,
        commit: &NewCommit,
        origin: &Origin,
    ) -> Result<Pointer, EngineError> {
        let Some(root) = &sources.project else {
            return Ok(Pointer::None);
        };
        if git::top_level(root)? != git::top_level(&commit.folder)? {
            let why = "the project is not in the repository of the commit";
            return Err(trailer::failed(why));
        }
        if matches!(origin, Origin::Trunk { .. }) {
            return Ok(Pointer::This);
        }
        let files = ProjectFiles::from_folder(root)?;
        if files.config.is_none() && files.rules.documents.is_empty() {
            return Ok(Pointer::None);
        }
        let Some(staged) = git::read_index(root, commit.index.as_deref())? else {
            return Ok(Pointer::Modified);
        };
        // What the files say counts: Git may have changed their line ends.
        let working = Project::read(files, &mut self.checker);
        let is_same = Project::read(staged, &mut self.checker) == working;
        Ok(if is_same {
            Pointer::This
        } else {
            Pointer::Modified
        })
    }

    fn shared(&mut self, sources: &Sources) -> Result<Vec<Layer>, EngineError> {
        let files = read_documents(&sources.user_rules, None)?;
        let user = Layer::read(USER, files, &mut self.checker);
        let mut names = BTreeSet::from(["", USER, PROJECT]);
        let mut layers = sources.organization.iter();
        if let Some(layer) = layers.find(|one| !names.insert(&one.name)) {
            let name = layer.name.clone();
            return Err(EngineError::LayerName { name });
        }
        let mut shared = sources.organization.clone();
        shared.push(user);
        Ok(shared)
    }

    fn project(&mut self, sources: &Sources, view: View) -> Result<Read, EngineError> {
        let Some(root) = &sources.project else {
            return Ok(Read {
                project: Project::read(ProjectFiles::default(), &mut self.checker),
                origin: Origin::Folder,
                working: None,
            });
        };
        if !root.is_dir() {
            let path = root.display().to_string();
            return Err(EngineError::ProjectFolder { path });
        }
        let working = Project::read(ProjectFiles::from_folder(root)?, &mut self.checker);
        let in_folder = |origin| Read {
            project: working.clone(),
            origin,
            working: None,
        };
        if !sources.git.trunk {
            return Ok(in_folder(Origin::Folder));
        }
        if view == View::Working {
            let why = "this is a preview".to_owned();
            return Ok(in_folder(Origin::FolderBecause(why)));
        }
        match read_trunk(root, sources.git.trunk_ref.as_deref())? {
            Trunk::Absent(why) => Ok(in_folder(Origin::FolderBecause(why))),
            Trunk::Found(commit, files) => Ok(Read {
                project: Project::read(files, &mut self.checker),
                origin: Origin::Trunk {
                    branch: commit.branch,
                    commit: commit.id,
                    date: commit.date,
                },
                working: Some(working),
            }),
        }
    }
}

/// The faults of every file, and those that show when the layers are seen
/// together.
fn all_faults(shared: &[Layer], project: &Project) -> Vec<Fault> {
    let layers = shared.iter().chain([&project.layer]);
    let mut faults: Vec<Fault> = layers.flat_map(|one| one.faults.clone()).collect();
    faults.extend(scale::faults(shared, project));
    faults
}

/// Names the branch before each of the project's files that was read from it, as
/// Git does.
fn on_trunk(mut faults: Vec<Fault>, origin: &Origin) -> Vec<Fault> {
    if let Origin::Trunk { branch, .. } = origin {
        let own = faults.iter_mut().filter(|fault| fault.layer == PROJECT);
        own.for_each(|fault| fault.file = format!("{branch}:{}", fault.file));
    }
    faults
}
