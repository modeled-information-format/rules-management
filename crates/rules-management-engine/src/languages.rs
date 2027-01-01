//! The language names of GitHub Linguist.

use std::collections::HashSet;
use std::sync::LazyLock;

static NAMES: LazyLock<HashSet<&str>> =
    LazyLock::new(|| include_str!("../data/languages.txt").lines().collect());

/// What is wrong with `name`, if it is no language name. The message has the name
/// in the right case, if only that is wrong.
pub fn fault(name: &str) -> Option<String> {
    if NAMES.contains(name) {
        return None;
    }
    let near = NAMES.iter().find(|one| one.eq_ignore_ascii_case(name));
    let hint = near.map_or_else(
        || "use a name from GitHub Linguist, such as Rust".to_owned(),
        |near| format!("write '{near}'"),
    );
    Some(format!("'{name}' is not a language name: {hint}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_those_of_linguist() {
        assert_eq!(NAMES.len(), 869);
        for name in ["Rust", "C++", "C#", "Common Lisp", "TypeScript"] {
            assert_eq!(fault(name), None);
        }
        assert!(fault("rust").is_some_and(|one| one.ends_with("write 'Rust'")));
        assert!(fault("Rustt").is_some_and(|one| one.contains("GitHub Linguist")));
    }
}
