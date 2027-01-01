//! The assembled set as Markdown.

use crate::assembly::{AssembledSet, Origin, Selected, Undecided};
use crate::document::{EntryKind, one_line};
use crate::error::EngineError;
use crate::project::FILE;

/// The most characters that one part has. A single entry that is longer stands
/// in a part of its own.
pub const PART_LIMIT: usize = 25_000;

/// The address of the text.
const ADDRESS: &str = "rules:///assembled";

/// A heading and the items below it.
type Section = (&'static str, Vec<String>);

impl AssembledSet {
    /// The text for the assistant, in as many parts as it needs. The same set
    /// gives the same bytes.
    #[must_use]
    pub fn parts(&self) -> Vec<String> {
        let sections = self.sections();
        let whole: String = sections.iter().map(whole_section).collect();
        let whole = self.head(1, 1) + &whole;
        if length(&whole) <= PART_LIMIT {
            return vec![whole];
        }
        // The head grows with the numbers in it, so it is measured with large ones.
        let room = PART_LIMIT.saturating_sub(length(&self.head(9_998, 9_999)));
        let bodies = split(&sections, room);
        let total = bodies.len();
        let numbered = bodies.iter().enumerate();
        numbered
            .map(|(at, body)| self.head(at + 1, total) + body)
            .collect()
    }

    /// One part, where the first is 1.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Part`] if there is no such part.
    pub fn part(&self, part: usize) -> Result<String, EngineError> {
        let mut texts = self.parts();
        let parts = texts.len();
        if part == 0 || part > parts {
            return Err(EngineError::Part { part, parts });
        }
        Ok(texts.swap_remove(part - 1))
    }

    fn of(&self, kind: EntryKind) -> Vec<String> {
        let all = self.selected.iter();
        all.filter(|one| one.entry.kind == kind)
            .map(entry)
            .collect()
    }

    fn head(&self, part: usize, parts: usize) -> String {
        let of = |kind| {
            let all = self.selected.iter();
            all.filter(|one| one.entry.kind == kind).count()
        };
        let next = if part < parts {
            format!(" The next part is `{ADDRESS}/{}`.", part + 1)
        } else {
            String::new()
        };
        format!(
            "# Rules for this project\n\nSet: {}, {}, {} undecided. Part {part} of {parts}.{next}\n{}",
            count(of(EntryKind::Rule), "rule"),
            count(of(EntryKind::Preference), "preference"),
            self.undecided.len(),
            origin(&self.origin),
        )
    }

    fn sections(&self) -> Vec<Section> {
        let pending = self.pending.iter();
        let pending =
            pending.map(|one| format!("{one}. It takes effect after a merge and a fetch."));
        let mut sections = vec![
            ("Rules (binding)", self.of(EntryKind::Rule)),
            ("Preferences (not binding)", self.of(EntryKind::Preference)),
            ("Undecided", self.undecided.iter().map(undecided).collect()),
            ("Pending on this branch", pending.collect()),
            ("Notes", self.notes.clone()),
        ];
        // Nothing that a file says can add a heading or an item. The first two
        // sections are the entries, which [`entry`] has made safe.
        let others = sections.iter_mut().skip(2);
        let items = others.flat_map(|(_, items)| items);
        items.for_each(|item| *item = format!("- {}", one_line(item)));
        sections.retain(|(_, items)| !items.is_empty());
        sections
    }
}

fn length(text: &str) -> usize {
    text.chars().count()
}

fn heading(name: &str) -> String {
    format!("\n## {name}\n\n")
}

fn whole_section((name, items): &Section) -> String {
    let mut text = heading(name);
    for (at, item) in items.iter().enumerate() {
        if at > 0 {
            text.push_str(gap(item));
        }
        text.push_str(item);
        text.push('\n');
    }
    text
}

/// What stands before an item that follows another: an empty line before an
/// entry, which has its own heading.
fn gap(item: &str) -> &'static str {
    if item.starts_with('#') { "\n" } else { "" }
}

/// Fills each body up to `room`. A section that goes on repeats its heading.
fn split(sections: &[Section], room: usize) -> Vec<String> {
    let mut bodies = Vec::new();
    let mut body = String::new();
    for (name, items) in sections {
        let mut start = heading(name);
        for item in items {
            let line = format!("{}{item}\n", gap(item));
            let size = length(&body) + length(&start) + length(&line);
            if size > room && !body.is_empty() {
                bodies.push(std::mem::take(&mut body));
                start = heading(name);
            }
            // Below a heading of its own, an item needs no second empty line.
            let line = if start.is_empty() {
                &line
            } else {
                line.trim_start()
            };
            body.push_str(&start);
            body.push_str(line);
            start.clear();
        }
    }
    bodies.push(body);
    bodies
}

fn count(number: usize, noun: &str) -> String {
    let end = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{end}")
}

fn origin(origin: &Origin) -> String {
    match origin {
        Origin::Folder => String::new(),
        Origin::FolderBecause(why) => {
            format!("Project rules: the working folder, because {why}.\n")
        },
        Origin::Trunk {
            branch,
            commit,
            date,
        } => {
            let short = commit.get(..7).unwrap_or(commit);
            format!("Project rules: {branch} at {short}, {date}.\n")
        },
    }
}

/// An entry under a heading of its own: the heading that opens its body, or
/// else its ID. Below it stand its line and the rest of the body.
fn entry(one: &Selected) -> String {
    let lock = if one.is_held { ", locked" } else { "" };
    let line = format!(
        "{} `{}`, {}{lock}",
        one.entry.statement, one.entry.id, one.layer
    );
    let body = lines(&one.entry.body);
    let (first, rest) = body.split_once('\n').unwrap_or((&body, ""));
    let (title, rest) = match atx(first) {
        Some((_, title)) => (one_line(title), rest),
        None => (one.entry.id.to_string(), body.as_str()),
    };
    format!(
        "### {title}\n\n- {}{}",
        one_line(&line),
        block(&nested(rest))
    )
}

/// The level and the text of a line that is a heading with `#`.
fn atx(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    let is_heading = (1..=6).contains(&level) && text.starts_with(' ');
    is_heading.then(|| (level, text.trim()))
}

/// The body with one kind of line end, and without other control characters
/// and empty lines around it.
fn lines(body: &str) -> String {
    // Each of these ends a line for some reader.
    let body = body
        .replace("\r\n", "\n")
        .replace(['\r', '\u{2028}', '\u{2029}'], "\n")
        .replace(
            |one: char| one.is_control() && one != '\n' && one != '\t',
            "",
        );
    body.trim_matches('\n').to_owned()
}

/// The headings of a body moved below the heading of its entry, which has level
/// 3. Lines of code stay as they are.
fn nested(body: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut fence: Option<&str> = None;
    // Whether the line before can be the text of a heading that a line below marks.
    let mut is_paragraph = false;
    for line in body.split('\n') {
        let start = line.trim_start();
        let indent = &line[..line.len() - start.len()];
        if let Some(mark) = fence {
            if start.starts_with(mark) {
                fence = None;
            }
            out.push(line.to_owned());
            continue;
        }
        fence = ["```", "~~~"]
            .into_iter()
            .find(|mark| start.starts_with(mark));
        let under = start.trim_end();
        let marks = |mark: char| !under.is_empty() && under.chars().all(|one| one == mark);
        let below = [('=', 1), ('-', 2)]
            .into_iter()
            .find(|(mark, _)| marks(*mark));
        if let (Some((_, level)), true) = (below, is_paragraph) {
            if let Some(text) = out.pop() {
                out.push(deeper(level, text.trim()));
            }
            is_paragraph = false;
            continue;
        }
        is_paragraph = fence.is_none()
            && !under.is_empty()
            && atx(start).is_none()
            && !under.starts_with(['-', '*', '+', '>', '|', '<']);
        match atx(start) {
            Some((level, text)) => out.push(format!("{indent}{}", deeper(level, text))),
            None => out.push(line.to_owned()),
        }
    }
    out.join("\n")
}

/// A heading of `level`, moved three levels down. Markdown has six.
fn deeper(level: usize, text: &str) -> String {
    format!("{} {text}", "#".repeat((level + 3).min(6)))
}

/// Text of a body as it stands below the line of its entry. Each line is
/// indented, so that it is part of the item and cannot pass for a heading or an
/// entry.
fn block(text: &str) -> String {
    let text = text.trim_matches('\n');
    if text.is_empty() {
        return String::new();
    }
    let lines = text.split('\n').map(|line| {
        if line.is_empty() {
            "\n".to_owned()
        } else {
            format!("\n  {line}")
        }
    });
    format!("\n{}", lines.collect::<String>())
}

fn undecided(one: &Undecided) -> String {
    let missing: Vec<String> = one.missing.iter().map(|it| format!("no {it}")).collect();
    format!(
        "`{}` is left out: the project has {}. `{FILE}` can set it.",
        one.id,
        missing.join(" and ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Entry;

    /// A set of so many rules, with notes behind them.
    fn set(rules: usize, statement: &str) -> AssembledSet {
        let selected = (0..rules).map(|number| Selected {
            entry: Entry {
                id: format!("test.rule-{number:04}").parse().unwrap(),
                kind: EntryKind::Rule,
                statement: statement.to_owned(),
                body: String::new(),
                locked: false,
                applies_to: std::collections::BTreeMap::new(),
                digest: String::new(),
            },
            layer: "user".to_owned(),
            is_held: false,
        });
        AssembledSet {
            selected: selected.collect(),
            undecided: Vec::new(),
            notes: vec!["A note.".to_owned()],
            pending: Vec::new(),
            origin: Origin::Folder,
        }
    }

    #[test]
    fn a_long_text_comes_in_parts_that_leave_nothing_out() {
        // The letters outside ASCII show that characters are counted, and not bytes.
        let set = set(
            1000,
            "The assistant shall prüfen übermäßig größere Änderungen.",
        );
        let parts = set.parts();
        assert!(parts.len() > 2);
        for (at, part) in parts.iter().enumerate() {
            assert!(length(part) <= PART_LIMIT);
            assert!(part.contains(&format!("Part {} of {}.", at + 1, parts.len())));
            let next = format!("The next part is `rules:///assembled/{}`.", at + 2);
            assert_eq!(part.contains(&next), at + 1 < parts.len());
            assert!(
                part.contains("\n## Rules (binding)\n\n### test.rule-"),
                "{at}"
            );
        }
        let text = parts.concat();
        for number in 0..1000 {
            let id = format!("`test.rule-{number:04}`");
            assert_eq!(text.matches(&id).count(), 1, "{id}");
        }
        assert_eq!(text.matches("- A note.").count(), 1);
        assert!(length(&parts[0]) > PART_LIMIT - 500, "a part is filled");
    }

    #[test]
    fn a_text_is_split_only_when_it_is_longer_than_the_limit() {
        let one = |size: usize| set(1, &"ü".repeat(size)).parts();
        let characters = |text: &str| text.char_indices().count();
        let rest = characters(&one(1)[0]) - 1;
        let full = one(PART_LIMIT - rest);
        assert_eq!((full.len(), characters(&full[0])), (1, PART_LIMIT));
        assert_eq!(one(PART_LIMIT - rest + 1).len(), 2);
    }

    #[test]
    fn a_part_that_is_not_there_is_an_error() {
        let set = set(1, "The assistant shall stop.");
        assert_eq!(set.part(1).unwrap(), set.parts()[0]);
        assert!(set.part(0).is_err() && set.part(2).is_err());
    }
}
