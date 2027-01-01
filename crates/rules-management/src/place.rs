//! Which project the rules are for, and how the server is told.

use std::path::PathBuf;

use clap::{ArgMatches, Args, Command, FromArgMatches};
use mcpref_server::{App, Feature, ServerBuilder, StartError};
use rules_management_engine::{Choices, GitChoices};

/// The options that the server and the commands share.
#[derive(Debug, Args)]
pub struct PlaceArgs {
    /// The project's folder. Default: the nearest folder upward with a project file or a `.git`.
    #[arg(long, value_name = "FOLDER")]
    project: Option<PathBuf>,
    /// Read the project's rules from the trunk. Off by default. Runs `git`, and never fetches.
    #[arg(long, overrides_with = "no_git_trunk")]
    git_trunk: bool,
    /// Read the project's rules from the working folder, whatever the user's file says.
    #[arg(long, overrides_with = "git_trunk")]
    no_git_trunk: bool,
    /// The trunk, such as origin/develop. Needs trunk reading. Default: the branch that origin/HEAD names.
    #[arg(long, value_name = "REF")]
    git_trunk_ref: Option<String>,
}

impl PlaceArgs {
    /// What was chosen.
    #[must_use]
    pub fn choices(&self) -> Choices {
        let is_given = self.git_trunk || self.no_git_trunk;
        Choices {
            project: self.project.clone(),
            git: GitChoices {
                trunk: is_given.then_some(self.git_trunk),
                trunk_ref: self.git_trunk_ref.clone(),
                trailer: None,
            },
        }
    }
}

/// The assembled rules, and the place where the tools work.
pub struct Rules;

impl Feature for Rules {
    fn options(&self, _: &App, command: Command) -> Command {
        PlaceArgs::augment_args(command)
    }

    fn add(
        &self,
        _: &App,
        options: &ArgMatches,
        builder: ServerBuilder,
    ) -> Result<ServerBuilder, StartError> {
        let place = PlaceArgs::from_arg_matches(options).map_err(|error| StartError::Parts {
            source: Box::new(error),
        })?;
        Ok(join(place.choices(), builder))
    }
}

/// Without the crate that serves something, the options change nothing.
#[cfg(not(any(feature = "resources", feature = "tools")))]
fn join(_: Choices, builder: ServerBuilder) -> ServerBuilder {
    builder
}

#[cfg(any(feature = "resources", feature = "tools"))]
fn join(choices: Choices, builder: ServerBuilder) -> ServerBuilder {
    rules_management_custom::serve(choices, crate::ARTIFACTS);
    #[cfg(feature = "resources")]
    let builder = builder.resources(std::sync::Arc::new(rules_management_custom::Assembled));
    builder
}
