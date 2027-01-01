//! Reading every source and assembling the set.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::artifact::{Artifact, Artifacts};
use crate::assembly::{AssembledSet, Explained, Origin, assemble, explain};
use crate::checker::Checker;
use crate::config::{GitChoices, GitSettings};
use crate::error::EngineError;
use crate::folder::{Files, is_document, is_hidden, read_documents, unreadable};
use crate::folders::Folders;
use crate::git::{self, Trunk, read_trunk};
use crate::layer::{Fault, Layer};
use crate::pending::changes;
use crate::project::{PROJECT, Project, ProjectFiles};
use crate::record;
use crate::scale;
use crate::trailer::{self, AuditLog, Message, NewCommit, Pointer};

/// The name of the user's layer.
pub const USER: &str = "user";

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

/// What a person can choose about the sources on the command line.
#[derive(Debug, Clone, Default)]
pub struct Choices {
    /// The project's folder, if it is named.
    pub project: Option<PathBuf>,
    /// The switches that are given.
    pub git: GitChoices,
}

impl Sources {
    /// Finds the sources from the folder `here`, and reads the user's file and
    /// the organization layers that it names.
    ///
    /// # Errors
    ///
    /// Returns an error if the user's file is not valid, if an organization
    /// layer cannot be read, or if no folder for the user's rules is known.
    pub fn find(
        engine: &mut Engine,
        artifacts: &dyn Artifacts,
        folders: &Folders,
        here: &Path,
        choices: &Choices,
    ) -> Result<Self, EngineError> {
        let file = folders.read_user_file()?;
        let named = choices.project.as_ref().map(|project| {
            let project = here.join(project);
            std::path::absolute(&project).map_err(|source| unreadable(&project, source))
        });
        let project = named.transpose()?.map_or_else(
            || folders.project_of(here),
            |named| folders.is_project(&named).then_some(named),
        );
        let user_rules = folders.user_rules()?;
        let git = choices.git.clone().over(file.git.clone())?;
        let organization = artifacts.read(&file, folders)?.into_iter();
        let organization = organization.map(|one| engine.organization_layer(one));
        Ok(Self {
            organization: organization.collect::<Result<_, _>>()?,
            user_rules,
            project,
            git,
        })
    }
}

/// Whether a path in an artifact leads out of it.
fn leaves(path: &Path) -> bool {
    path.is_absolute()
        || path
            .components()
            .any(|one| matches!(one, Component::ParentDir | Component::CurDir))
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
pub struct Read {
    /// Those that decide.
    pub project: Project,
    /// Where they were read.
    pub origin: Origin,
    /// Those in the working folder, if others decide.
    pub working: Option<Project>,
}

/// Loads, checks and assembles.
#[derive(Debug)]
pub struct Engine {
    pub(crate) checker: Checker,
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

    /// Reads an organization layer from the files of its artifact. Files that are
    /// hidden, or are no documents, are left alone. The faults of the others are
    /// in the layer.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::LayerName`] if the name belongs to another layer,
    /// and [`EngineError::Artifact`] if there is no document.
    pub fn organization_layer(&mut self, artifact: Artifact) -> Result<Layer, EngineError> {
        let Artifact {
            name,
            digest,
            mut documents,
            mut refused,
        } = artifact;
        if ["", USER, PROJECT].contains(&name.as_str()) {
            return Err(EngineError::LayerName { name });
        }
        documents.retain(|(path, _)| !is_hidden(Path::new(path)) && is_document(Path::new(path)));
        // A path that leaves the artifact is no hidden file.
        refused.retain(|(path, _)| leaves(Path::new(path)) || !is_hidden(Path::new(path)));
        // An organization layer that is gone must not look like an empty one.
        if documents.is_empty() && refused.is_empty() {
            return Err(EngineError::Artifact {
                name,
                reason: "it holds no document at its path".to_owned(),
            });
        }
        let files = Files { documents, refused };
        let mut layer = Layer::read(&name, files, &mut self.checker);
        layer.digest = Some(digest);
        Ok(layer)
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
        let (shared, read) = self.checked(sources, view)?;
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

    /// Every entry of every layer, and whether the set has it. By ID, and then
    /// with the nearest layer first.
    ///
    /// # Errors
    ///
    /// As [`Self::assemble`].
    pub fn explain(
        &mut self,
        sources: &Sources,
        today: Date,
    ) -> Result<Vec<Explained>, EngineError> {
        let (shared, read) = self.checked(sources, View::InForce)?;
        Ok(explain(&shared, &read.project, today))
    }

    /// The layers and the project, which have no fault.
    pub(crate) fn checked(
        &mut self,
        sources: &Sources,
        view: View,
    ) -> Result<(Vec<Layer>, Read), EngineError> {
        let shared = self.shared(sources)?;
        let read = self.project(sources, view)?;
        let faults = on_trunk(all_faults(&shared, &read.project), &read.origin);
        if faults.is_empty() {
            Ok((shared, read))
        } else {
            Err(EngineError::Refused { faults })
        }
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
        log: &AuditLog,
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
        let today = TimeZone::UTC.to_datetime(log.now).date();
        let set = self.assemble(sources, View::InForce, today)?;
        let pointer = self.pointer(sources, commit, &set.origin)?;
        let digest = record::of_set(&set);
        let value = trailer::value(&set, &digest, pointer, &sources.organization, USER)?;
        let line = format!("{}: {value}", trailer::KEY);
        let mut after = git::with_trailer(message.text, message.comment.as_deref(), &line)?;
        after.extend(message.rest);
        // First the log, so that no trailer has a digest that the log does not know.
        let project = sources.project.as_deref();
        record::trailer(&log.path, log.now, &set, &digest, &value, project)
            .map_err(|source| not_logged(log, &source))?;
        trailer::replace(&commit.message, &after)
    }

    /// Logs the ID of the last commit in `folder`, if it has a trailer with a digest.
    /// Does nothing if the trailer is off.
    ///
    /// # Errors
    ///
    /// Returns an error if `git` fails or the log cannot be written.
    pub fn record_commit(
        sources: &Sources,
        folder: &Path,
        log: &AuditLog,
    ) -> Result<(), EngineError> {
        if !sources.git.trailer {
            return Ok(());
        }
        let (id, values) = git::last_commit(folder, trailer::KEY)?;
        let value = values.iter().rfind(|one| one.starts_with(record::START));
        value.map_or(Ok(()), |value| {
            record::commit(&log.path, log.now, value, &id)
                .map_err(|source| not_logged(log, &source))
        })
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
        let mut in_force = |files| {
            let mut project = Project::read(files, &mut self.checker);
            project.layer.unused.clear();
            project
        };
        let is_same = in_force(files) == in_force(staged);
        Ok(if is_same {
            Pointer::This
        } else {
            Pointer::Modified
        })
    }

    pub(crate) fn shared(&mut self, sources: &Sources) -> Result<Vec<Layer>, EngineError> {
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
fn not_logged(log: &AuditLog, source: &std::io::Error) -> EngineError {
    let path = log.path.display();
    trailer::failed(format!("cannot write the audit log '{path}': {source}"))
}

pub fn all_faults(shared: &[Layer], project: &Project) -> Vec<Fault> {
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
