//! Organization layers in a program that was built without the feature `content-oci`.

use rules_management_engine::{Artifact, Artifacts, EngineError, Folders, UserFile};

/// Refuses a file that names a layer, so that none is left out in silence.
pub struct NoMounts;

impl Artifacts for NoMounts {
    fn read(&self, file: &UserFile, _: &Folders) -> Result<Vec<Artifact>, EngineError> {
        if file.mount.is_empty() {
            return Ok(Vec::new());
        }
        let fault = "this program was built without the Cargo feature 'content-oci'";
        Err(EngineError::Mounts {
            faults: vec![fault.to_owned()],
        })
    }
}
