//! What an organization layer comes from, and who reads it.

use crate::config::UserFile;
use crate::error::EngineError;
use crate::folders::Folders;

/// The files of one organization layer, after the digest of its artifact was checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Artifact {
    /// The name of the layer.
    pub name: String,
    /// The digest of the artifact.
    pub digest: String,
    /// The path and the content of each document.
    pub documents: Vec<(String, Vec<u8>)>,
    /// The path of each file that may not be read, and why.
    pub refused: Vec<(String, String)>,
}

/// Reads the artifacts that the user's file names. The engine knows no OCI, so the program gives it
/// a reader.
pub trait Artifacts {
    /// The artifact of each mount, in the order of the file, farthest first.
    ///
    /// # Errors
    ///
    /// Returns an error if one of them cannot be used. None is left out in silence.
    fn read(&self, file: &UserFile, folders: &Folders) -> Result<Vec<Artifact>, EngineError>;
}

/// Reads no artifact, for work that needs the settings and no rules. Sources that are found with it
/// must never be assembled.
#[derive(Debug, Clone, Copy, Default)]
pub struct NotRead;

impl Artifacts for NotRead {
    fn read(&self, _: &UserFile, _: &Folders) -> Result<Vec<Artifact>, EngineError> {
        Ok(Vec::new())
    }
}
