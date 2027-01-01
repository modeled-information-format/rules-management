//! The resource `rules:///assembled`.

use mcpref_core::{Answer, CallContext, ResourceProvider};
use rmcp::ErrorData;
use rmcp::model::{
    CacheScope, ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, ResourceTemplate,
};
use rules_management_engine::{EngineError, View};
use serde_json::json;

use crate::place::{Failure, Place};

const ADDRESS: &str = "rules:///assembled";
const MARKDOWN: &str = "text/markdown";
const ABOUT: &str = "The rules and preferences for AI assistants that are in force for this project. \
                     Each reading assembles them again.";

/// The assembled text, and each of its later parts.
#[derive(Debug, Clone, Copy, Default)]
pub struct Assembled;

/// The number of the part that an address names.
fn part(uri: &str) -> Option<usize> {
    let rest = uri.strip_prefix(ADDRESS)?;
    if rest.is_empty() {
        return Some(1);
    }
    let digits = rest.strip_prefix('/')?;
    let number = digits.parse().ok()?;
    // One address for each part: `02` and `+2` are none.
    (format!("{number}") == digits).then_some(number)
}

impl ResourceProvider for Assembled {
    fn resources(&self) -> Vec<Resource> {
        vec![
            Resource::new(ADDRESS, "assembled")
                .with_title("Rules for this project")
                .with_description(ABOUT)
                .with_mime_type(MARKDOWN),
        ]
    }

    fn templates(&self) -> Vec<ResourceTemplate> {
        let mut later = ResourceTemplate::new(format!("{ADDRESS}/{{part}}"), "assembled part");
        later.description =
            Some("A later part of a long text. Each part says how many there are.".to_owned());
        later.mime_type = Some(MARKDOWN.to_owned());
        vec![later]
    }

    fn owns(&self, uri: &str) -> bool {
        part(uri).is_some()
    }

    fn read(
        &self,
        request: ReadResourceRequestParams,
        _: CallContext,
    ) -> Answer<'_, ReadResourceResponse> {
        Box::pin(async move {
            let uri = request.uri;
            let number = part(&uri).unwrap_or_default();
            let text = Place::Served
                .run(move |work| {
                    let today = work.today();
                    let set = work.engine.assemble(&work.sources, View::InForce, today)?;
                    set.part(number)
                })
                .await
                .map_err(|failure| refusal(failure, &uri))?;
            let contents = ResourceContents::text(text, uri).with_mime_type(MARKDOWN);
            let result = ReadResourceResult::new(vec![contents])
                // The files can change at any time.
                .with_ttl_ms(0)
                .with_cache_scope(CacheScope::Private);
            Ok(result.into())
        })
    }
}

fn refusal(failure: Failure, uri: &str) -> ErrorData {
    match failure {
        Failure::Engine(error @ EngineError::Part { .. }) => {
            ErrorData::invalid_params(error.to_string(), Some(json!({ "uri": uri })))
        },
        Failure::Engine(error) => {
            let problem = error.problem();
            let fix = &problem.suggested_fix.description;
            let message = format!("{}. Fix: {fix}", problem.detail);
            ErrorData::internal_error(message, serde_json::to_value(&problem).ok())
        },
        Failure::Stopped => ErrorData::internal_error("the work stopped", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_has_one_address() {
        assert_eq!(part("rules:///assembled"), Some(1));
        assert_eq!(part("rules:///assembled/2"), Some(2));
        for other in [
            "rules:///assembled/",
            "rules:///assembled/02",
            "rules:///assembled/+2",
            "rules:///assembled2",
            "rules:///other",
        ] {
            assert_eq!(part(other), None, "{other}");
        }
    }
}
