//! Makes an OCI layout for the tests.

use std::fs;
use std::path::Path;

use mcpref_content_oci::Digest;

/// A layout in `folder` with these files, and the digest of its manifest.
pub fn layout(folder: &Path, files: &[(&str, &str)]) -> String {
    let blobs = folder.join("blobs/sha256");
    fs::create_dir_all(&blobs).unwrap();
    let store = |bytes: &[u8]| {
        let digest = Digest::of(bytes);
        fs::write(blobs.join(digest.hex()), bytes).unwrap();
        digest
    };
    let layers = files.iter().map(|(path, text)| {
        let blob = store(text.as_bytes());
        serde_json::json!({
            "mediaType": "text/markdown",
            "digest": blob.to_string(),
            "size": text.len(),
            "annotations": { "org.opencontainers.image.title": path },
        })
    });
    let layers: Vec<_> = layers.collect();
    let manifest = serde_json::json!({ "schemaVersion": 2, "layers": layers }).to_string();
    let digest = store(manifest.as_bytes()).to_string();
    let version = r#"{"imageLayoutVersion":"1.0.0"}"#;
    fs::write(folder.join("oci-layout"), version).unwrap();
    let index = serde_json::json!({ "manifests": [{ "digest": digest }] });
    fs::write(folder.join("index.json"), index.to_string()).unwrap();
    digest
}
