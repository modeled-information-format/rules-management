//! The check of one document against MIF and the ontology.

use std::collections::HashMap;

use mif_ontology::{OntologyCheck, Severity, Target, parse_full_definition};
use serde::Deserialize;
use serde_json::Value;

use crate::document::{Document, EntryFields, EntryKind, WaiverFields};
use crate::error::EngineError;
use crate::record::of_document;
use crate::scale::RiskScale;

const ONTOLOGY_ID: &str = "ai-rules";
const ONTOLOGIES: [(&str, &str); 3] = [
    (
        "ai-rules.ontology.yaml",
        include_str!("../../../ontologies/ai-rules.ontology.yaml"),
    ),
    (
        "mif-base.ontology.yaml",
        include_str!("../../../ontologies/parents/mif-base.ontology.yaml"),
    ),
    (
        "shared-traits.ontology.yaml",
        include_str!("../../../ontologies/parents/shared-traits.ontology.yaml"),
    ),
];

/// Checks documents against the ontologies in the program.
#[derive(Debug)]
pub struct Checker {
    ontologies: OntologyCheck,
}

impl Checker {
    /// Prepares the check.
    pub fn new() -> Result<Self, EngineError> {
        let mut definitions = HashMap::new();
        for (name, yaml) in ONTOLOGIES {
            let definition = parse_full_definition(yaml, name)?;
            definitions.insert(definition.metadata.id.clone(), definition);
        }
        let ontologies = OntologyCheck::new(definitions)?;
        Ok(Self { ontologies })
    }

    /// Reads one document, or gives each of its faults.
    pub fn read(&mut self, content: &[u8]) -> Result<Document, Vec<String>> {
        let one = |fault: String| vec![fault];
        let text = std::str::from_utf8(content).map_err(|_| one("it is not UTF-8 text".into()))?;
        let (frontmatter, body) =
            mif_frontmatter::parse_markdown(text).map_err(|fault| one(fault.to_string()))?;
        let record = mif_frontmatter::md_to_jsonld(&frontmatter, &body)
            .map_err(|fault| one(fault.to_string()))?;
        let mut faults = self.faults(&record);
        let mut document = document(&record);
        if let Ok(Document::Entry(entry) | Document::Unused(entry, _)) = &mut document {
            entry.digest = of_document(content);
            body.trim_end().clone_into(&mut entry.body);
        }
        if faults.is_empty() {
            return document.map_err(|unfit| match unfit {
                Unfit::Form(fault) => one(fault),
                Unfit::Content(faults) => faults,
            });
        }
        // The checks above have found a wrong form already.
        if let Err(Unfit::Content(others)) = document {
            faults.extend(others);
        }
        Err(faults)
    }

    fn faults(&mut self, record: &Value) -> Vec<String> {
        let mut faults = match mif_schema::validate_document(record) {
            Ok(()) => Vec::new(),
            Err(fault) if fault.messages().is_empty() => vec![fault.to_string()],
            Err(fault) => fault.messages().to_vec(),
        };
        if mif_ontology::ontology_id(record) != Some(ONTOLOGY_ID) {
            faults.push(format!("ontology.id: it has to be '{ONTOLOGY_ID}'"));
            return faults;
        }
        let problems = self
            .ontologies
            .record_and_relationships(record, None, &mut |_| Target::Other);
        let errors = problems
            .iter()
            .filter(|problem| problem.code.severity(true) == Severity::Error);
        faults.extend(errors.map(|problem| format!("{}: {}", problem.place, problem.message)));
        faults
    }
}

/// Why a record makes no document.
enum Unfit {
    /// A field is missing or has the wrong type.
    Form(String),
    /// What the fields say is wrong.
    Content(Vec<String>),
}

fn document(record: &Value) -> Result<Document, Unfit> {
    let entity = record.get("entity").unwrap_or(&Value::Null);
    let kind = entity.get("entity_type").and_then(Value::as_str);
    let made = match kind {
        Some("ai-rule") => fields::<EntryFields>(entity)?.into_document(EntryKind::Rule),
        Some("ai-preference") => {
            fields::<EntryFields>(entity)?.into_document(EntryKind::Preference)
        },
        Some("ai-rule-waiver") => fields::<WaiverFields>(entity)?.into_document(),
        Some("risk-scale") => fields::<RiskScale>(entity)?.into_document(),
        Some(other) => {
            return Err(Unfit::Form(format!(
                "entity.entity_type: '{other}' is not one of ai-rule, ai-preference, ai-rule-waiver \
             and risk-scale"
            )));
        },
        None => return Err(Unfit::Form("entity.entity_type: it is missing".to_owned())),
    };
    made.map_err(Unfit::Content)
}

fn fields<T: for<'de> Deserialize<'de>>(entity: &Value) -> Result<T, Unfit> {
    T::deserialize(entity).map_err(|fault| Unfit::Form(format!("entity: {fault}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ontologies_in_the_program_have_no_problem() {
        let checker = Checker::new().unwrap();
        for (name, _) in ONTOLOGIES {
            let id = name.trim_end_matches(".ontology.yaml");
            assert_eq!(checker.ontologies.ontology(id), Vec::new(), "{id}");
            assert!(checker.ontologies.undefined_traits(id).is_empty(), "{id}");
        }
    }

    #[test]
    fn every_attribute_of_the_examples_can_be_judged() {
        let mut checker = Checker::new().unwrap();
        for example in [
            include_str!("../../../examples/rules/git.no-force-push.md"),
            include_str!("../../../examples/rules/rust.no-unwrap.md"),
            include_str!("../../../examples/rules/writing.short-sentences.md"),
            include_str!("../../../examples/rules/waiver.git.no-force-push.md"),
            include_str!("../../../examples/rules/risk-scale.md"),
        ] {
            assert_eq!(checker.read(example.as_bytes()).err(), None);
        }
        assert_eq!(checker.ontologies.unusable(ONTOLOGY_ID).count(), 0);
    }
}
