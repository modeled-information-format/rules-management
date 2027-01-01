//! The project that the server serves, and the way to its rules.

use std::path::Path;
use std::sync::OnceLock;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use mcpref_tools::ToolError;
use rules_management_engine::{Artifacts, Choices, Engine, EngineError, Folders, Sources};

/// A tool is made before the options are read, and cannot be given them. One program serves one project.
static SERVED: OnceLock<(Choices, Reader)> = OnceLock::new();

/// What reads the organization layers.
type Reader = &'static (dyn Artifacts + Sync);

/// Says which project to serve, and what reads the organization layers. Only the first call counts.
pub fn serve(choices: Choices, artifacts: Reader) {
    let _ = SERVED.set((choices, artifacts));
}

/// Where a tool works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// In the project that the server serves. Without a server there is none, and no rules.
    Served,
    /// In a folder for temporary files, for the safety tests.
    StandIn,
}

/// The engine, and what it works on.
pub struct Work {
    pub engine: Engine,
    pub sources: Sources,
    pub now: Timestamp,
}

impl Work {
    /// Today in UTC.
    pub fn today(&self) -> Date {
        TimeZone::UTC.to_datetime(self.now).date()
    }
}

impl Place {
    /// Finds the sources again for each call, because the user's file can change.
    fn sources(self, engine: &mut Engine) -> Result<Sources, EngineError> {
        if self == Self::StandIn {
            return Ok(Sources {
                project: Some(std::env::temp_dir()),
                ..Sources::default()
            });
        }
        let Some((choices, artifacts)) = SERVED.get() else {
            return Ok(Sources::default());
        };
        let here = std::env::current_dir().map_err(|source| EngineError::Read {
            path: Path::new(".").display().to_string(),
            source,
        })?;
        let folders = Folders::new(|name| std::env::var_os(name));
        Sources::find(engine, *artifacts, &folders, &here, choices)
    }

    /// Runs the engine on a thread of its own, because it reads files and can start `git`.
    pub async fn run<T: Send + 'static>(
        self,
        work: impl FnOnce(&mut Work) -> Result<T, EngineError> + Send + 'static,
    ) -> Result<T, Failure> {
        let task = move || {
            let mut engine = Engine::new()?;
            let sources = self.sources(&mut engine)?;
            let mut all = Work {
                engine,
                sources,
                now: Timestamp::now(),
            };
            work(&mut all)
        };
        let result = tokio::task::spawn_blocking(task).await;
        result
            .map_err(|_| Failure::Stopped)?
            .map_err(Failure::Engine)
    }
}

/// Why there is no result.
pub enum Failure {
    /// The engine says why.
    Engine(EngineError),
    /// The work ended with a panic.
    Stopped,
}

impl From<Failure> for ToolError {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Engine(error) => {
                let problem = error.problem();
                let fix = problem.suggested_fix.description;
                Self::new(format!("{}. Fix: {fix}", problem.detail))
            },
            Failure::Stopped => Self::new("the work stopped because of a fault in the program"),
        }
    }
}
