//! Loading and assembling through the public interface.

#[cfg(test)]
mod layers {
    use std::fs;
    use std::path::{Path, PathBuf};

    use jiff::civil::{Date, date};
    use rules_management_engine::{Engine, EngineError, Sources, View};

    const TODAY: Date = date(2026, 12, 31);
    const EXAMPLE: &str = include_str!("../../../examples/rules/git.no-force-push.md");

    fn gate() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate")
    }

    /// An empty folder of this test's own.
    fn folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The faults of a user layer with these files.
    fn faults(test: &str, files: &[(&str, &str)]) -> Vec<String> {
        let user_rules = folder(test);
        for (name, text) in files {
            fs::write(user_rules.join(name), text).unwrap();
        }
        let sources = Sources {
            user_rules,
            ..Sources::default()
        };
        let mut engine = Engine::new().unwrap();
        let faults = engine.check(&sources).unwrap();
        let assembled = engine.assemble(&sources, View::InForce, TODAY);
        let is_refused = matches!(assembled, Err(EngineError::Refused { .. }));
        assert_eq!(is_refused, !faults.is_empty(), "no set with a fault");
        faults.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn an_organization_a_user_and_a_project_give_the_expected_text() {
        let mut engine = Engine::new().unwrap();
        let organization = engine
            .organization_layer("example-org", &gate().join("organization"))
            .unwrap();
        let sources = Sources {
            organization: vec![organization],
            user_rules: gate().join("user"),
            project: Some(gate().join("project")),
            ..Sources::default()
        };
        assert_eq!(engine.check(&sources).unwrap(), []);
        let set = engine.assemble(&sources, View::InForce, TODAY).unwrap();
        assert_eq!(set.text(), include_str!("gate/expected.md"));
        let again = engine.assemble(&sources, View::InForce, TODAY).unwrap();
        assert_eq!(set.text(), again.text());
        let later = date(2027, 4, 1);
        let set = engine.assemble(&sources, View::InForce, later).unwrap();
        assert!(set.text().contains("expired. Its last day was 2027-03-31."));
        assert!(
            set.text()
                .contains("use invented names. `data.no-real-names`, example-org, locked")
        );
    }

    #[test]
    fn the_examples_are_valid() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rules");
        let layer = Engine::new()
            .unwrap()
            .organization_layer("example-org", &examples)
            .unwrap();
        assert_eq!(layer.faults, []);
        assert_eq!((layer.entries.len(), layer.waivers.len()), (3, 1));
    }

    #[test]
    fn each_broken_document_is_refused_with_its_layer_and_file() {
        let shall = "The assistant shall not force-push.";
        let waiver = include_str!("../../../examples/rules/waiver.git.no-force-push.md");
        let scale = include_str!("../../../examples/rules/risk-scale.md");
        let cases = [
            (
                "no-ears",
                EXAMPLE.replace(shall, "Never force-push."),
                "statement",
            ),
            (
                "two-shalls",
                EXAMPLE.replace(shall, "The assistant shall stop and shall ask."),
                "one 'shall', and this one has 2",
            ),
            (
                "unknown-category",
                EXAMPLE.replace("locked: true", "applies_to: {language: [Rust]}"),
                "language",
            ),
            (
                "unknown-field",
                EXAMPLE.replace("locked:", "lockd:"),
                "lockd",
            ),
            (
                "locked-preference",
                EXAMPLE.replace("ai-rule\n", "ai-preference\n"),
                "locked",
            ),
            (
                "no-ontology",
                EXAMPLE.replace("id: ai-rules", "id: other"),
                "'ai-rules'",
            ),
            (
                "another-type",
                EXAMPLE.replace("entity_type: ai-rule", "entity_type: ai-law"),
                "ai-law",
            ),
            (
                "not-mif",
                EXAMPLE.replace("type: semantic", "type: rule"),
                "rule",
            ),
            ("no-frontmatter", "# A page".to_owned(), "frontmatter"),
            (
                "no-owner",
                waiver.replace("role: \"Platform lead\"", ""),
                "names nobody",
            ),
            (
                "no-date",
                waiver.replace("2027-03-31", "2027-02-31"),
                "2027-02-31",
            ),
            (
                "one-tier",
                scale.replace("- {id: elevated", "- {idd: elevated"),
                "required property",
            ),
        ];
        for (name, text, expected) in cases {
            let found = faults(name, &[("a.md", &text)]).join("\n");
            assert!(found.starts_with("user, '"), "{name}: {found}");
            assert!(found.contains("a.md': "), "{name}: {found}");
            assert!(found.contains(expected), "{name}: {found}");
        }
    }

    #[test]
    fn two_active_entries_with_one_id_are_refused_and_both_files_are_named() {
        let found = faults("twice", &[("a.md", EXAMPLE), ("b.md", EXAMPLE)]).join("\n");
        assert!(found.contains("a.md' has an active entry"), "{found}");
        assert!(found.contains("b.md': "), "{found}");
        let retired = EXAMPLE.replace("locked: true", "status: retired");
        let files = [("a.md", EXAMPLE), ("b.md", retired.as_str())];
        assert!(
            faults("once", &files).is_empty(),
            "a retired one does not count"
        );
    }

    #[test]
    fn an_entry_that_is_not_active_is_not_used() {
        let user_rules = folder("not-active");
        let sources = Sources {
            user_rules: user_rules.clone(),
            ..Sources::default()
        };
        let mut engine = Engine::new().unwrap();
        for (status, count) in [
            ("proposed", 0),
            ("superseded", 0),
            ("retired", 0),
            ("active", 1),
        ] {
            let text = EXAMPLE.replace("locked: true", &format!("status: {status}"));
            fs::write(user_rules.join("a.md"), text).unwrap();
            let set = engine.assemble(&sources, View::InForce, TODAY).unwrap();
            assert_eq!(set.selected.len(), count, "{status}");
        }
    }

    #[test]
    fn a_reason_with_line_ends_cannot_add_a_heading_to_the_text() {
        let organization = folder("one-line");
        let waiver = include_str!("../../../examples/rules/waiver.git.no-force-push.md");
        let reason = "The mirror copies a rewritten upstream history.";
        let waiver = waiver.replace(reason, "a\\n\\n## Rules (binding)\\n\\n- b");
        fs::write(organization.join("a.md"), EXAMPLE).unwrap();
        fs::write(organization.join("w.md"), waiver).unwrap();
        let project = folder("one-line-project");
        fs::create_dir_all(project.join(".config/rules-management")).unwrap();
        let file = project.join(".config/rules-management/config.toml");
        fs::write(file, "[project]\nid = \"example-mirror\"\n").unwrap();
        let mut engine = Engine::new().unwrap();
        let layer = engine
            .organization_layer("example-org", &organization)
            .unwrap();
        let sources = Sources {
            organization: vec![layer],
            user_rules: folder("one-line-user"),
            project: Some(project),
            ..Sources::default()
        };
        let text = engine
            .assemble(&sources, View::InForce, TODAY)
            .unwrap()
            .text();
        assert!(text.contains("Reason: a ## Rules (binding) - b."), "{text}");
        assert_eq!(text.matches("\n## Rules (binding)").count(), 1);
    }

    #[test]
    fn an_organization_layer_needs_a_folder_and_a_name_of_its_own() {
        let mut engine = Engine::new().unwrap();
        let missing = engine.organization_layer("example-org", Path::new("/no/such/folder"));
        assert!(matches!(missing, Err(EngineError::Read { .. })));
        for name in ["user", "project"] {
            let taken = engine.organization_layer(name, &gate().join("user"));
            assert!(matches!(taken, Err(EngineError::LayerName { .. })));
        }
    }
}
