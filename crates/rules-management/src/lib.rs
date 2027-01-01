//! This project's server: its name, and what it adds to the server of the template.

#[cfg(not(feature = "content-oci"))]
mod no_mounts;
mod place;

use mcpref_server::App;
use rules_management_engine::Artifacts;

pub use place::PlaceArgs;

/// What reads the organization layers that the user's file names.
#[cfg(feature = "content-oci")]
pub const ARTIFACTS: &(dyn Artifacts + Sync) = &rules_management_mounts::OciArtifacts;

/// What refuses organization layers, in a program that cannot read them.
#[cfg(not(feature = "content-oci"))]
pub const ARTIFACTS: &(dyn Artifacts + Sync) = &no_mounts::NoMounts;

/// The namespace: a domain that you control, in reverse.
const NAMESPACE: &str = "io.github.modeled-information-format";

/// The name that clients see.
const NAME: &str = "rules-management";

/// What the server does, in at most 100 characters.
const DESCRIPTION: &str =
    "Rules and preferences for AI assistants, one assembled set for each project";

/// What this project adds to the server, one entry for each crate of its own.
const OWN: &[fn(App) -> App] = &[
    |app| app.feature(&place::Rules),
    #[cfg(feature = "tools")]
    |app| app.tools(rules_management_custom::register),
];

/// The server, with this project's name and everything that it adds.
pub fn app() -> App {
    let app = App::new(NAMESPACE, NAME, DESCRIPTION, env!("CARGO_PKG_VERSION"));
    OWN.iter().fold(app, |app, add| add(app))
}
