//! The tool `rules_save_entry`.

use std::collections::{BTreeMap, BTreeSet};

use mcpref_core::CallContext;
use mcpref_tools::{Registry, Text, ToolError, WriteTool};
use rmcp::model::{ElicitRequestParams, ElicitationAction};
use rules_management_engine::{
    Categories, Category, Change, Draft, EngineError, EntryKind, Owner, Plan, RuleId,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::find_entries::line;
use crate::place::{Place, Work};

/// Adds the tool to the server.
pub fn register(registry: &mut Registry) {
    registry.write(Tool(Place::Served));
}

struct Tool(Place);

/// The entry as it should be.
#[derive(Serialize, Deserialize, JsonSchema, Clone)]
struct Input {
    /// Whose entry it is.
    layer: Layer,
    /// The permanent ID, in lower case with a dot, such as `git.no-force-push`. An entry of the layer with this ID is replaced.
    rule_id: String,
    /// What to do.
    action: Action,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Layer {
    /// The user's own entries, for every project.
    User,
    /// The entries of this project, which everybody who works on it shares.
    Project,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    /// Write this entry. What is left out is not kept from the old one.
    Save(Box<Entry>),
    /// Keep the document of the entry, and use it no more.
    Retire {},
}

#[derive(Serialize, Deserialize, JsonSchema, Clone)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// Whether the assistant has to follow it.
    kind: Kind,
    /// A short name for people, such as `No force-push`.
    title: String,
    /// One EARS sentence with one "shall", such as `When writing prose, the assistant shall keep each sentence under 25 words.`
    statement: String,
    /// Why it is there, in a sentence or two.
    reason: String,
    /// For a rule: no nearer layer can replace or exclude it. Off if left out.
    locked: Option<bool>,
    /// The projects it is for. Every project if left out.
    applies_to: Option<AppliesTo>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Kind {
    /// It is binding.
    Rule,
    /// It is a wish, and not binding.
    Preference,
}

/// A project has to match each category that is named, with one value or more.
#[derive(Serialize, Deserialize, JsonSchema, Clone)]
#[serde(deny_unknown_fields)]
struct AppliesTo {
    /// Languages as GitHub names them, such as `Rust`.
    languages: Option<Vec<String>>,
    /// Frameworks, platforms and tools in lower case, such as `axum`.
    technologies: Option<Vec<String>>,
    /// Forms of software as in publiccode.yml, such as `standalone/backend` or `library`.
    forms: Option<Vec<String>>,
    /// What the software is for, such as `education`.
    domains: Option<Vec<String>>,
    /// Tiers of the organization's risk scale.
    risk_tiers: Option<Vec<String>>,
    /// Categories of your own, each with its values.
    other: Option<BTreeMap<String, Vec<String>>>,
}

impl From<AppliesTo> for Categories {
    fn from(from: AppliesTo) -> Self {
        let known = [
            (Category::Languages, from.languages),
            (Category::Technologies, from.technologies),
            (Category::Forms, from.forms),
            (Category::Domains, from.domains),
            (Category::RiskTier, from.risk_tiers),
        ];
        let known = known.into_iter().filter_map(|(name, all)| Some((name, all?)));
        let other = from.other.into_iter().flatten();
        let other = other.map(|(name, all)| (Category::Other(name), all));
        let set = |all: Vec<String>| all.into_iter().collect::<BTreeSet<_>>();
        known.chain(other).map(|(name, all)| (name, set(all))).collect()
    }
}

/// A form without fields: the user only says yes or no.
fn yes_or_no(message: String) -> Result<ElicitRequestParams, ToolError> {
    let schema = serde_json::from_value(json!({"type": "object", "properties": {}}));
    let requested_schema =
        schema.map_err(|fault| ToolError::new(format!("the form cannot be made: {fault}")))?;
    Ok(ElicitRequestParams::FormElicitationParams {
        meta: None,
        message,
        requested_schema,
    })
}

impl WriteTool for Tool {
    const NAME: &'static str = "rules_save_entry";
    const DESCRIPTION: &'static str = "Writes one rule or preference for AI assistants to the layer of the user or \
        of the project, or retires one. Use it when the user wants an assistant to always or never do something. \
        The user sees the whole entry and has to agree, so do not ask them first. Look with `rules_find_entries` \
        whether the entry is there already. An organization's entries cannot be changed.";
    const IDEMPOTENT: bool = true;
    const OPEN_WORLD: bool = false;
    type Input = Input;
    type Output = Text;

    fn target(input: &Input) -> String {
        // The ID was not checked yet, and could hold anything.
        let id: Result<RuleId, _> = input.rule_id.parse();
        let id = id.map_or_else(|_| "an invalid ID".to_owned(), |id| id.to_string());
        format!("{} entry {id}", owner(input.layer).name())
    }

    fn stand_in() -> (Self, Input) {
        let entry = Entry {
            kind: Kind::Preference,
            title: "Short sentences".to_owned(),
            statement: "The assistant shall write short sentences.".to_owned(),
            reason: "They are easier to read.".to_owned(),
            locked: None,
            applies_to: None,
        };
        let input = Input {
            layer: Layer::Project,
            rule_id: "writing.short-sentences".to_owned(),
            action: Action::Save(Box::new(entry)),
        };
        (Self(Place::StandIn), input)
    }

    async fn run(&self, input: Input, context: CallContext) -> Result<Text, ToolError> {
        let draft = draft(input)?;
        let document = uuid()?;
        let (plan, project) = self
            .0
            .run({
                let draft = draft.clone();
                move |work| {
                    let plan = work.engine.plan(&work.sources, &draft, work.now, &document)?;
                    Ok((plan, work.sources.project.clone()))
                }
            })
            .await?;
        let question = question(&draft, &plan, project.as_deref());
        let form = yes_or_no(question)?;
        let answer = context.input.ask("confirm", form, &|_| true)?;
        if answer.action != ElicitationAction::Accept {
            return Ok(Text("The user did not agree. Nothing was written.".to_owned()));
        }
        let text = self
            .0
            .run(move |work| {
                plan.write()?;
                // The file is written, whatever else is wrong.
                let report = report(work, &draft, &plan);
                Ok(report.unwrap_or_else(|error| {
                    format!("Written to `{}`. {}", plan.path.display(), but(&error))
                }))
            })
            .await?;
        Ok(Text(text))
    }
}

const fn owner(layer: Layer) -> Owner {
    match layer {
        Layer::User => Owner::User,
        Layer::Project => Owner::Project,
    }
}

fn draft(input: Input) -> Result<Draft, ToolError> {
    let id = input.rule_id.parse();
    let id = id.map_err(|fault: rules_management_engine::RuleIdError| ToolError::new(fault.to_string()))?;
    let change = match input.action {
        Action::Retire {} => Change::Retire,
        Action::Save(entry) => Change::Save {
            kind: match entry.kind {
                Kind::Rule => EntryKind::Rule,
                Kind::Preference => EntryKind::Preference,
            },
            title: entry.title,
            statement: entry.statement,
            reason: entry.reason,
            locked: entry.locked.unwrap_or(false),
            applies_to: entry.applies_to.map(Categories::from).unwrap_or_default(),
        },
    };
    Ok(Draft {
        owner: owner(input.layer),
        id,
        change,
    })
}

/// A random UUID (version 4).
fn uuid() -> Result<String, ToolError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|_| ToolError::new("the system gives no random numbers; try again"))?;
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex = format!("{:032x}", u128::from_be_bytes(bytes));
    let part = |from: usize, to: usize| hex.get(from..to).unwrap_or_default();
    Ok([part(0, 8), part(8, 12), part(12, 16), part(16, 20), part(20, 32)].join("-"))
}

/// What the user agrees to. It holds nothing that changes from call to call, or the user would be asked again.
fn question(draft: &Draft, plan: &Plan, project: Option<&std::path::Path>) -> String {
    let layer = draft.owner.name();
    let path = project.and_then(|root| plan.path.strip_prefix(root).ok());
    let path = path.unwrap_or(&plan.path).display();
    let old = plan.old.as_ref();
    let Change::Save {
        kind,
        title,
        statement,
        reason,
        locked,
        applies_to,
    } = &draft.change
    else {
        let statement = &plan.new.statement;
        return format!("Retire `{}` in the {layer} layer?\n\n{statement}\n\nFile: {path}", draft.id);
    };
    let kind = match kind {
        EntryKind::Rule => "rule, binding",
        EntryKind::Preference => "preference, not binding",
    };
    let lock = if *locked { ", locked" } else { "" };
    let what = if old.is_some() { "Replace" } else { "Save" };
    let mut lines = vec![
        format!("{what} `{}` in the {layer} layer?", draft.id),
        String::new(),
        statement.clone(),
        String::new(),
        format!("Title: {title}"),
        format!("Kind: {kind}{lock}"),
        format!("For: {}", projects(applies_to)),
        format!("Reason: {}", reason.trim()),
    ];
    if let Some(old) = old {
        lines.push(format!("Before: {}", old.statement));
    }
    lines.push(format!("File: {path}"));
    lines.join("\n")
}

fn projects(categories: &Categories) -> String {
    if categories.is_empty() {
        return "every project".to_owned();
    }
    let parts = categories.iter().map(|(category, values)| {
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        format!("{category} {}", values.join(" or "))
    });
    parts.collect::<Vec<_>>().join("; ")
}

/// What to say when a change was made, and the rules cannot be assembled after it.
pub fn but(error: &EngineError) -> String {
    format!("The rules cannot be assembled until something else is corrected: {error}")
}

fn report(work: &mut Work, draft: &Draft, plan: &Plan) -> Result<String, EngineError> {
    let path = plan.path.display();
    let is_projects = draft.owner == Owner::Project;
    if is_projects && work.engine.waits_for_merge(&work.sources)? {
        return Ok(format!(
            "Written to `{path}`. The trunk decides the rules of this project, so the change takes effect after \
             it is merged and fetched."
        ));
    }
    let today = work.today();
    let all = work.engine.explain(&work.sources, today)?;
    let same = all.iter().filter(|one| one.entry.id == draft.id);
    let same: Vec<String> = same.map(line).collect();
    Ok(format!("Written to `{path}`. Now:\n\n{}", same.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_document_gets_a_random_uuid() {
        let (one, other) = (uuid().unwrap(), uuid().unwrap());
        assert_ne!(one, other);
        let lengths: Vec<usize> = one.split('-').map(str::len).collect();
        assert_eq!(lengths, [8, 4, 4, 4, 12]);
        assert_eq!(one.as_bytes()[14], b'4');
        assert!(b"89ab".contains(&one.as_bytes()[19]));
    }
}
