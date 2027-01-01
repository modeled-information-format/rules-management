//! What a client may mount while the server runs. Only the operator decides that.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use mcpref_content::Refused;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::digest::shown;
use crate::{Digest, Domain, Domains, Kind, Limits, Make, Mounts, OciError, Written};

/// The most files that the refusal of a request names.
const NAMED: usize = 10;

/// What separates the names of a path on this system. Elsewhere than on Windows, a backslash is a
/// part of a name.
const SEPARATORS: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };

/// The most characters of a source that a fault repeats.
const SHOWN: usize = 80;

/// The sources that the operator allows for a mount at run time. Nothing else makes one, so a list
/// is never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sources(Vec<String>);

impl Sources {
    /// Takes the sources as the operator wrote them. Each is the start of a source: a folder that
    /// holds layouts, as a full path or a path that starts with `./`.
    ///
    /// # Errors
    ///
    /// [`OciError::NoRuntimeSource`] when there is none, and [`OciError::BadRuntimeSource`] when one
    /// is empty, has `..` in it, or is no such folder, so that no request could ever name a source
    /// under it.
    pub fn new(written: &[String]) -> Result<Self, OciError> {
        if written.is_empty() {
            return Err(OciError::NoRuntimeSource);
        }
        let sources = written.iter().map(|text| {
            let bad = |reason| OciError::BadRuntimeSource {
                text: shown(text, SHOWN),
                reason,
            };
            let start = text.trim().trim_end_matches(SEPARATORS);
            if start.is_empty() {
                return Err(bad("it names nothing, which would allow every source"));
            }
            if leaves(start) {
                return Err(bad("it has '..' in it"));
            }
            // A request names a folder in one of these two ways, and never a registry.
            let first = start.split(SEPARATORS).next();
            if !Path::new(start).is_absolute() && first != Some(".") {
                return Err(bad(
                    "it is not a folder that a request can name; write a full path, or start it with './'",
                ));
            }
            Ok(start.to_owned())
        });
        sources.collect::<Result<_, _>>().map(Self)
    }

    /// Checks the source of a request, before anything of it is read. The source has to be one of
    /// the allowed sources, or a folder below one. The texts are compared: no link is followed.
    ///
    /// # Errors
    ///
    /// [`OciError::SourceNotAllowed`] when it is neither, or has `..` in it.
    pub fn allow(&self, source: &str) -> Result<(), OciError> {
        let place = source.rsplit_once('@').map_or(source, |(place, _)| place);
        let is_under = |start: &String| {
            let rest = place.strip_prefix(start.as_str());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(SEPARATORS))
        };
        if leaves(place) || !self.0.iter().any(is_under) {
            return Err(OciError::SourceNotAllowed {
                place: shown(place, SHOWN),
            });
        }
        Ok(())
    }
}

/// Whether a path has `..` in it, with which it could leave the folder that its start names.
fn leaves(path: &str) -> bool {
    path.split(['/', '\\']).any(|name| name == "..")
}

/// What a client gives to mount an artifact. It has no key: only the operator names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MountRequest {
    /// The layout folder of the artifact, then `@sha256:` and the digest of its manifest, such as
    /// `/packs/review@sha256:0123...`. It has to be under a source that the operator allows.
    pub source: String,
    /// The name of the new domain: 1 to 63 lower-case letters, digits, and hyphens. Every URI and
    /// the name of every prompt of the mount carries it.
    pub domain: String,
    /// A folder inside the artifact. Leave it out for the whole artifact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What everything under `path` is: `prompts`, `resources`, or `skills`. Leave it out when
    /// the artifact has folders with these names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// What a client gives to remove a domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnmountRequest {
    /// The name of the domain. Only a domain that was mounted while the server ran can be removed.
    pub domain: String,
    /// What [`Runtime::named`] found in the domain, once it was asked. No client can give it.
    #[serde(skip)]
    named: OnceLock<Option<Digest>>,
}

impl UnmountRequest {
    /// A request to remove this domain.
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            named: OnceLock::new(),
        }
    }
}

/// What a request added.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Mounted {
    /// The name of the new domain.
    pub domain: String,
    /// The digest of the manifest of its artifact.
    pub digest: Digest,
    /// How many files it holds of each kind, in the order of [`Kind::ALL`].
    pub counts: [usize; 3],
    /// How many files were passed over, because they cannot be served.
    pub skipped: usize,
}

/// Mounts and unmounts while the server runs, within what the operator allows.
pub struct Runtime {
    domains: Arc<Domains>,
    limits: Limits,
    makers: &'static [(Kind, Make)],
    sources: Sources,
    key: Option<String>,
    skips_bad_content: bool,
    /// Held while a request has an artifact in memory that is not served yet.
    loading: Mutex<()>,
}

impl Runtime {
    /// Works on these domains, within these limits, with these kinds of content, and only from
    /// these sources.
    pub const fn new(
        domains: Arc<Domains>,
        limits: Limits,
        makers: &'static [(Kind, Make)],
        sources: Sources,
    ) -> Self {
        Self {
            domains,
            limits,
            makers,
            sources,
            key: None,
            skips_bad_content: false,
            loading: Mutex::new(()),
        }
    }

    /// Names the file of the public key that every mount at run time must be signed with. A
    /// request cannot name or change it.
    #[must_use]
    pub fn key(mut self, file: Option<String>) -> Self {
        self.key = file;
        self
    }

    /// Says whether the operator lets a mount go on without the files that cannot be served.
    #[must_use]
    pub const fn skipping(mut self, skips: bool) -> Self {
        self.skips_bad_content = skips;
        self
    }

    /// The digest of the artifact of a domain, if there is such a domain.
    pub fn digest(&self, domain: &str) -> Option<Digest> {
        self.domains.digest(domain)
    }

    /// Mounts what a request names, after every check that a mount of the start passes. The files
    /// come from [`Domain::load`], and so from [`Limits::tree`], as at the start. `check` gets the
    /// new domain alone, as the last step before it is served, and may still refuse it: for a name
    /// that another source of the server gives too, with [`OciError::Clash`].
    ///
    /// The artifact is read from disk here, so do not call this on a thread that must not wait.
    /// Only one call at a time reads an artifact: the others wait. So the requests of a client hold
    /// one artifact in memory beside those that are served, however many there are at once.
    ///
    /// # Errors
    ///
    /// [`OciError::SourceNotAllowed`] before anything is read. Then
    /// what [`Mounts::check`] and [`Domain::load`] return, with [`OciError::NotSigned`] among it,
    /// [`OciError::DomainTaken`], [`OciError::TooManyMounts`], [`OciError::NotServed`], and what
    /// `check` returns. When it fails, the server serves exactly what it served before.
    pub fn mount(
        &self,
        request: &MountRequest,
        check: &dyn Fn(&Arc<Domains>) -> Result<(), OciError>,
    ) -> Result<Mounted, OciError> {
        self.sources.allow(&request.source)?;
        let mut written = Mounts::default();
        written.written(Written {
            r#type: Some("oci".to_owned()),
            source: Some(request.source.clone()),
            domain: Some(request.domain.clone()),
            path: request.path.clone(),
            kind: request.kind.clone(),
            // The key of the operator, so that the one way to the files checks the signature.
            key: self.key.clone(),
        });
        let unread = || OciError::BadMount {
            mount: 1,
            reason: "it could not be read".to_owned(),
        };
        let checked = written.check(&self.limits);
        let mut checked =
            checked.map_err(|faults| faults.into_iter().next().unwrap_or_else(unread))?;
        let mount = checked.pop().ok_or_else(unread)?;
        // Before the artifact is read: a request that cannot be met costs little.
        if self.domains.digest(&mount.domain).is_some() {
            return Err(OciError::DomainTaken {
                domain: mount.domain,
            });
        }
        self.limits.check_mounts(self.domains.len() + 1)?;
        let _turn = self.loading.lock().unwrap_or_else(PoisonError::into_inner);
        let (domain, refused) = Domain::load(&mount, &self.limits, self.makers)?;
        if !refused.is_empty() && !self.skips_bad_content {
            return Err(OciError::NotServed {
                domain: mount.domain,
                count: refused.len(),
                files: listed(&refused),
            });
        }
        let alone = Arc::new(Domains::default());
        alone.add(&mount.domain, domain.clone())?;
        check(&alone)?;
        let counts = Kind::ALL.map(|kind| domain.count(kind));
        self.domains
            .admit(&mount.domain, domain, self.limits.mounts)?;
        Ok(Mounted {
            domain: mount.domain,
            digest: mount.digest,
            counts,
            skipped: refused.len(),
        })
    }

    /// The digest of the artifact that the domain of a request holds now, if there is such a
    /// domain. The request keeps the answer, and [`Self::unmount`] then removes only that artifact.
    /// Call it for the record of a change that is written before the change.
    pub fn named(&self, request: &UnmountRequest) -> Option<Digest> {
        let now = || self.domains.digest(&request.domain);
        *request.named.get_or_init(now)
    }

    /// Removes a domain that a request added, and gives the digest of its artifact.
    ///
    /// # Errors
    ///
    /// [`OciError::NoSuchDomain`] when there is none with this name,
    /// [`OciError::StartUpDomain`] when the operator gave it at the start, and
    /// [`OciError::DomainChanged`] when [`Self::named`] was asked for this request and the domain
    /// holds another artifact now.
    pub fn unmount(&self, request: &UnmountRequest) -> Result<Digest, OciError> {
        self.domains.remove(&request.domain, &request.named)
    }
}

/// The first files that cannot be served, each on a line with its reason.
fn listed(refused: &[Refused]) -> String {
    let mut lines = String::new();
    for file in refused.iter().take(NAMED) {
        // Writing to a `String` cannot fail.
        let _ = write!(lines, "\n  {}: {}", file.path, file.reason);
    }
    lines
}
