//! The tool `rules_find_entries`.

use mcpref_core::CallContext;
use mcpref_tools::{ReadTool, Registry, Text, ToolError, page_text};
use rules_management_engine::{Category, EntryKind, Explained, Use};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::place::Place;

/// Below the limit of a result, with room for the line about the next page.
const PAGE: usize = 20_000;

/// Adds the tool to the server.
pub fn register(registry: &mut Registry) {
    registry.read(Tool);
}

struct Tool;

/// Which entries to find. Each argument that is given has to fit.
#[derive(Serialize, Deserialize, JsonSchema, Default)]
struct Input {
    /// Words that the ID or the statement holds, in any case.
    text: Option<String>,
    /// The exact ID, such as `git.no-force-push`.
    rule_id: Option<String>,
    /// A category that the entry names: languages, technologies, forms, domains, `risk_tiers`, or one of your own.
    category: Option<String>,
    /// A value in that category, such as `Rust`. Without a category, a value in any of them.
    value: Option<String>,
    /// The name of a layer, such as `user` or `project`.
    layer: Option<String>,
    /// The cursor that the page before gave.
    cursor: Option<String>,
}

impl ReadTool for Tool {
    const NAME: &'static str = "rules_find_entries";
    const DESCRIPTION: &'static str = "Finds rules and preferences for AI assistants in every layer, and says for \
        each one whether it is in force for this project, and if not, why. Use it to see why a rule does or does \
        not apply, or before `rules_save_entry`. For the rules in force, read the resource `rules:///assembled`. \
        Without arguments it lists every entry.";
    const OPEN_WORLD: bool = false;
    type Input = Input;
    type Output = Text;

    fn sample() -> Input {
        Input::default()
    }

    async fn run(&self, input: Input, _: CallContext) -> Result<Text, ToolError> {
        let all = Place::Served
            .run(|work| {
                let today = work.today();
                work.engine.explain(&work.sources, today)
            })
            .await?;
        let found: Vec<String> = all.iter().filter(|one| input.fits(one)).map(line).collect();
        if found.is_empty() {
            return Ok(Text(format!("No entry fits. There are {}.", all.len())));
        }
        let head = format!("{} of {} entries:\n\n", found.len(), all.len());
        let part = page_text(&(head + &found.join("\n")), input.cursor.as_deref(), PAGE)?;
        let next = part.next.map(|cursor| {
            format!("\n\nThere is more. Call again with the same arguments and the cursor `{cursor}`.")
        });
        Ok(Text(part.content + &next.unwrap_or_default()))
    }
}

impl Input {
    fn fits(&self, one: &Explained) -> bool {
        let entry = &one.entry;
        let id = entry.id.to_string();
        let has_text = |text: &String| {
            let text = text.to_lowercase();
            id.contains(&text) || entry.statement.to_lowercase().contains(&text)
        };
        let has_category = |name: &String| entry.applies_to.keys().any(|one| is_named(one, name));
        let has_value = |value: &String| {
            let mut asked = entry.applies_to.iter().filter(|(category, _)| {
                let wanted = self.category.as_ref();
                wanted.is_none_or(|name| is_named(category, name))
            });
            asked.any(|(_, values)| values.iter().any(|one| one.eq_ignore_ascii_case(value)))
        };
        self.text.as_ref().is_none_or(has_text)
            && self.rule_id.as_ref().is_none_or(|wanted| *wanted == id)
            && self.category.as_ref().is_none_or(has_category)
            && self.value.as_ref().is_none_or(has_value)
            && self.layer.as_ref().is_none_or(|layer| *layer == one.layer)
    }
}

/// Whether a category has this name in a document.
fn is_named(category: &Category, name: &str) -> bool {
    match category {
        Category::RiskTier => name == "risk_tiers",
        Category::Other(own) => name == own,
        known => name == known.to_string(),
    }
}

/// One entry as an item of a list.
pub fn line(one: &Explained) -> String {
    let kind = match one.entry.kind {
        EntryKind::Rule => "rule",
        EntryKind::Preference => "preference",
    };
    // A statement has one line, which the engine has checked.
    format!(
        "- `{}` ({kind}, {}): {} **{}**",
        one.entry.id,
        one.layer,
        one.entry.statement,
        outcome(&one.used)
    )
}

fn outcome(used: &Use) -> String {
    let names = |all: &[Category]| {
        let all: Vec<String> = all.iter().map(ToString::to_string).collect();
        all.join(" and ")
    };
    match used {
        Use::Used { is_held: true } => "In force, and locked.".to_owned(),
        Use::Used { is_held: false } => "In force.".to_owned(),
        Use::Locked { by } => format!("Not used: {by} locked the rule."),
        Use::Replaced { by } => format!("Not used: the entry of {by} is nearer."),
        Use::Excluded => "Not used: the project file excludes it.".to_owned(),
        Use::Unfit(which) => format!("Not used: the project has other {}.", names(which)),
        Use::Undecided(which) => format!(
            "Undecided: the project has no {}. `rules_configure_project` can set it.",
            names(which)
        ),
        Use::Inactive(status) => format!("Not used: its status is {status}."),
    }
}
