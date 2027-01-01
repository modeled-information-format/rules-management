//! Reads the organization layers that the user's file names, from OCI artifacts.
//!
//! The crate `mcpref-content-oci` checks each digest and signature. This crate fetches an artifact
//! of a registry once, and keeps it in the cache folder of the user.

use std::fs;
use std::path::{Path, PathBuf};

use mcpref_content_oci::{Digest, Fetch, Limits, Mount, Mounts, OciError, Tree, Written};
use rules_management_engine::{
    Artifact, Artifacts, EngineError, Folders, MountTable, RegistryFiles, UserFile,
};

/// The most that is read from one artifact, and the most artifacts.
const LIMITS: Limits = Limits::DEFAULT;

/// Reads organization layers from OCI artifacts.
#[derive(Debug, Clone, Copy, Default)]
pub struct OciArtifacts;

impl Artifacts for OciArtifacts {
    fn read(&self, file: &UserFile, folders: &Folders) -> Result<Vec<Artifact>, EngineError> {
        let mut mounts = Mounts::default();
        for table in &file.mount {
            mounts.written(written(table));
        }
        let mounts = mounts
            .check(&LIMITS)
            .map_err(|faults| EngineError::Mounts {
                faults: faults.iter().map(ToString::to_string).collect(),
            })?;
        let read = |mount: &Mount| {
            let tree = if mount.registry.is_some() {
                from_registry(mount, &file.registry, &folders.artifacts()?)?
            } else {
                LIMITS.tree(mount).map_err(|fault| refused(mount, &fault))?
            };
            Ok(artifact(mount, tree))
        };
        mounts.iter().map(read).collect()
    }
}

/// The mount as the template reads it. Rules are no kind of content that a server serves, so there is
/// no kind.
fn written(table: &MountTable) -> Written {
    Written {
        r#type: table.r#type.clone(),
        source: table.source.clone(),
        domain: table.domain.clone(),
        path: table.path.clone(),
        kind: None,
        key: table.key.clone(),
    }
}

fn artifact(mount: &Mount, tree: Tree) -> Artifact {
    let documents = tree.files.into_iter().map(|file| (file.path, file.bytes));
    let refused = tree.refused.into_iter().map(|one| (one.path, one.reason));
    Artifact {
        name: mount.domain.clone(),
        digest: mount.digest.to_string(),
        documents: documents.collect(),
        refused: refused.collect(),
    }
}

fn refused(mount: &Mount, fault: &OciError) -> EngineError {
    EngineError::Artifact {
        name: mount.domain.clone(),
        reason: fault.to_string(),
    }
}

/// The files of an artifact at a registry: from the cache, or fetched into it.
fn from_registry(mount: &Mount, files: &RegistryFiles, cache: &Path) -> Result<Tree, EngineError> {
    let kept = cache.join(place(mount, files)?);
    if kept.exists() {
        match LIMITS.tree(&in_folder(mount, &kept)) {
            Ok(tree) => return Ok(tree),
            // The copy is damaged, so it is fetched again.
            Err(
                OciError::BadLayout { .. }
                | OciError::NoManifest { .. }
                | OciError::WrongDigest { .. },
            ) => fs::remove_dir_all(&kept).map_err(|source| unwritable(&kept, source))?,
            Err(fault) => return Err(refused(mount, &fault)),
        }
    }
    make_private(cache)?;
    let host = mount
        .registry
        .iter()
        .filter_map(|one| one.split('/').next());
    // The user's own file names the registry, and that allows it.
    let allowed: Vec<String> = host.map(ToOwned::to_owned).collect();
    let fetch = Fetch::new(&allowed, cache.to_owned())
        .auth_file(files.auth_file.as_ref().map(PathBuf::from))
        .policy(files.policy.as_ref().map(PathBuf::from));
    let fetched = fetch
        .fetch(mount, &LIMITS)
        .map_err(|fault| not_fetched(mount, &fault))?;
    // Nothing gets into the cache before its digest was checked.
    let tree = LIMITS
        .tree(fetched.mount())
        .map_err(|fault| refused(mount, &fault))?;
    match fs::rename(&fetched.mount().folder, &kept) {
        // Another process can have fetched the same artifact in the meantime.
        Err(source) if !kept.exists() => Err(unwritable(&kept, source)),
        _ => Ok(tree),
    }
}

/// The name of an artifact in the cache. It changes with the registry, the digest, and the content of
/// the key, or of the policy if there is no key: skopeo checks the signature in the fetch, and the copy
/// does not hold it. So a copy that was fetched without a key, or with another one, never counts as
/// signed.
fn place(mount: &Mount, files: &RegistryFiles) -> Result<String, EngineError> {
    let policy = files.policy.as_deref().map(Path::new);
    let (kind, file) = mount
        .key
        .as_deref()
        .map_or(("policy", policy), |key| ("key", Some(key)));
    let content = file.map(|path| {
        fs::read(path).map_err(|source| EngineError::Read {
            path: path.display().to_string(),
            source,
        })
    });
    let check = content.transpose()?;
    let check = check.map_or_else(|| "none".to_owned(), |content| Digest::of(&content).hex());
    let reference = mount.registry.as_deref().unwrap_or_default();
    let all = format!("{reference}\n{}\n{kind} {check}\n", mount.digest);
    Ok(Digest::of(all.as_bytes()).hex())
}

/// The mount of the copy in this folder.
fn in_folder(mount: &Mount, folder: &Path) -> Mount {
    let mut kept = mount.clone();
    folder.clone_into(&mut kept.folder);
    kept.registry = None;
    kept.key = None;
    kept
}

/// The template's words name options that this program does not have for its layers.
fn not_fetched(mount: &Mount, fault: &OciError) -> EngineError {
    let reason = match fault {
        OciError::BadKey { .. } => return refused(mount, fault),
        OciError::FetchTooSlow { seconds } => {
            format!("it took longer than {seconds} seconds and was stopped")
        },
        OciError::FetchTooLarge { most } => {
            format!("it is larger than {most} bytes, and the fetch was stopped")
        },
        OciError::NoScratch { reason } => format!("the cache folder cannot be used: {reason}"),
        other => other.to_string(),
    };
    EngineError::Fetch {
        name: mount.domain.clone(),
        reason,
    }
}

fn unwritable(path: &Path, source: std::io::Error) -> EngineError {
    EngineError::Save {
        path: path.display().to_string(),
        source,
    }
}

/// Makes the folder, for this user only.
fn make_private(folder: &Path) -> Result<(), EngineError> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .create(folder)
        .map_err(|source| unwritable(folder, source))
}
