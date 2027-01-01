//! The tool `rules_configure_project`.

use std::collections::BTreeSet;

use mcpref_core::CallContext;
use mcpref_tools::{Registry, Text, ToolError, WriteTool};
use rmcp::model::{ElicitRequestParams, ElicitResult, ElicitationAction, ElicitationSchema};
use rules_management_engine::{Categories, Category, Question, View};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::place::Place;
use crate::save_entry::but;

/// The choice that says that the project has no value at all.
const NONE: &str = "none of these";

const FILE: &str = ".config/rules-management/config.toml";

const LATER: &str = "The trunk decides the rules of this project, so the change takes effect after it is \
                     merged and fetched.";
const NOW: &str = "It is in force now. Read `rules:///assembled` again.";

/// Adds the tool to the server.
pub fn register(registry: &mut Registry) {
    registry.write(Tool(Place::Served));
}

struct Tool(Place);

/// It takes nothing: the questions go to the user.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Input {}

impl WriteTool for Tool {
    const NAME: &'static str = "rules_configure_project";
    const DESCRIPTION: &'static str = "Asks the user for what the project has not said about itself, such as its \
        risk tier or languages, and writes the answers to the project file. Use it when the assembled rules list \
        undecided entries. The user answers in a form, so do not ask them first. Nothing is written if they \
        decline. Read `rules:///assembled` again afterwards.";
    const DESTRUCTIVE: bool = false;
    const IDEMPOTENT: bool = true;
    const OPEN_WORLD: bool = false;
    type Input = Input;
    type Output = Text;

    fn target(_: &Input) -> String {
        "project file".to_owned()
    }

    fn stand_in() -> (Self, Input) {
        (Self(Place::StandIn), Input {})
    }

    async fn run(&self, _: Input, context: CallContext) -> Result<Text, ToolError> {
        let questions = self
            .0
            .run(|work| {
                let today = work.today();
                work.engine.questions(&work.sources, today)
            })
            .await?;
        if questions.is_empty() {
            return Ok(Text(
                "Nothing to ask: no entry is undecided. The project file was not changed."
                    .to_owned(),
            ));
        }
        let form = form(&questions)?;
        let fits = |answer: &ElicitResult| {
            answer.action != ElicitationAction::Accept || read(&questions, answer).is_some()
        };
        let answer = context.input.ask("categories", form, &fits)?;
        if answer.action != ElicitationAction::Accept {
            return Ok(Text(
                "The user did not answer. Nothing was written.".to_owned(),
            ));
        }
        let answers = read(&questions, &answer).unwrap_or_default();
        if answers.is_empty() {
            return Ok(Text(
                "The user left every question open. Nothing was written.".to_owned(),
            ));
        }
        let text = self
            .0
            .run(move |work| {
                let today = work.today();
                work.engine.configure(&work.sources, &answers)?;
                let set = work.engine.assemble(&work.sources, View::Working, today)?;
                // The file is written, whatever is wrong on the trunk.
                let after = match work.engine.waits_for_merge(&work.sources) {
                    Ok(true) => LATER.to_owned(),
                    Ok(false) => NOW.to_owned(),
                    Err(error) => but(&error),
                };
                Ok(report(&answers, set.undecided.len(), &after))
            })
            .await?;
        Ok(Text(text))
    }
}

fn report(answers: &Categories, undecided: usize, after: &str) -> String {
    let set = answers.iter().map(|(category, values)| {
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        let values = if values.is_empty() {
            "none".to_owned()
        } else {
            values.join(", ")
        };
        format!("- {category}: {values}")
    });
    let set: Vec<String> = set.collect();
    format!(
        "Written to `{FILE}`:\n\n{}\n\nEntries still undecided: {undecided}. {after}",
        set.join("\n")
    )
}

/// The name of a category in the form. Names of your own have a part before them, so that none is taken.
fn key(category: &Category) -> String {
    match category {
        Category::RiskTier => "risk_tier".to_owned(),
        Category::Other(name) => format!("other.{name}"),
        known => known.to_string(),
    }
}

/// The name of the field for values that the form does not offer.
fn more(key: &str) -> String {
    format!("{key}.more")
}

fn form(questions: &[Question]) -> Result<ElicitRequestParams, ToolError> {
    let mut fields = Map::new();
    for question in questions {
        let key = key(&question.category);
        if question.category == Category::RiskTier {
            fields.insert(key, tiers(question));
            continue;
        }
        let offered = question.offers.iter().map(|offer| offer.value.as_str());
        let offered: Vec<&str> = offered.chain([NONE]).collect();
        let about = format!(
            "All that the project has. Choose '{NONE}' if it has none. Leave it open to be asked again."
        );
        let list = json!({
            "type": "array",
            "title": title(&question.category),
            "description": about,
            "items": {"type": "string", "enum": offered},
        });
        fields.insert(key.clone(), list);
        // Every form of software is offered already.
        if question.category != Category::Forms {
            let text = json!({
                "type": "string",
                "title": format!("{}: others", title(&question.category)),
                "description": "Those that the list lacks, with commas between them.",
            });
            fields.insert(more(&key), text);
        }
    }
    let schema = json!({"type": "object", "properties": fields});
    let schema: Result<ElicitationSchema, _> = serde_json::from_value(schema);
    let requested_schema =
        schema.map_err(|fault| ToolError::new(format!("the form cannot be made: {fault}")))?;
    Ok(ElicitRequestParams::FormElicitationParams {
        meta: None,
        message: format!(
            "Some rules depend on what this project is. Your answers go to {FILE} in the project."
        ),
        requested_schema,
    })
}

fn title(category: &Category) -> String {
    match category {
        Category::Other(name) => name.clone(),
        known => {
            let name = known.to_string();
            let mut letters = name.chars();
            let first = letters.next().map(|one| one.to_ascii_uppercase());
            first.into_iter().chain(letters).collect()
        },
    }
}

fn tiers(question: &Question) -> Value {
    let choices = question.offers.iter().map(|offer| {
        let meaning = offer.meaning.as_deref().unwrap_or_default();
        json!({"const": offer.value, "title": format!("{}: {meaning}", offer.value)})
    });
    let choices: Vec<Value> = choices.collect();
    json!({
        "type": "string",
        "title": "Risk tier",
        "description": "What a fault in this project can do, from lowest to highest.",
        "oneOf": choices,
    })
}

/// What the user filled in, without the questions that were left open. `None` if it contradicts itself, or has
/// a value that was not offered.
fn read(questions: &[Question], answer: &ElicitResult) -> Option<Categories> {
    let empty = Map::new();
    let content = match &answer.content {
        Some(Value::Object(content)) => content,
        Some(_) => return None,
        None => &empty,
    };
    let mut answers = Categories::new();
    for question in questions {
        let key = key(&question.category);
        let is_offered = |one: &str| question.offers.iter().any(|offer| offer.value == one);
        let mut values = BTreeSet::new();
        let mut has_none = false;
        for value in chosen(content.get(&key))? {
            if value == NONE {
                has_none = true;
            } else if is_offered(value) {
                values.insert(value.to_owned());
            } else {
                return None;
            }
        }
        let written = content.get(&more(&key)).and_then(Value::as_str);
        let written = written.unwrap_or_default().split(',').map(str::trim);
        values.extend(written.filter(|one| !one.is_empty()).map(str::to_owned));
        if has_none && !values.is_empty() {
            return None;
        }
        if has_none || !values.is_empty() {
            answers.insert(question.category.clone(), values);
        }
    }
    Some(answers)
}

/// The values of a field: one, several, or none if it was left open.
fn chosen(field: Option<&Value>) -> Option<Vec<&str>> {
    match field {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(Value::String(one)) if one.is_empty() => Some(Vec::new()),
        Some(Value::String(one)) => Some(vec![one]),
        Some(Value::Array(all)) => all.iter().map(Value::as_str).collect(),
        Some(_) => None,
    }
}
