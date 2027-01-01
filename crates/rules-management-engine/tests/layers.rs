//! Loading and assembling through the public interface.

#[cfg(test)]
mod layers {
    use std::fs;
    use std::path::{Path, PathBuf};

    use jiff::civil::{Date, date};
    use rules_management_engine::{Artifact, Engine, EngineError, Sources, View};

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

    /// An artifact with the files of a folder.
    fn artifact(name: &str, folder: &Path) -> Artifact {
        let files = fs::read_dir(folder).unwrap().map(|one| one.unwrap().path());
        let mut documents: Vec<_> = files
            .map(|path| {
                let content = fs::read(&path).unwrap();
                let name = path.file_name().unwrap().to_string_lossy();
                (name.into_owned(), content)
            })
            .collect();
        documents.sort();
        Artifact {
            name: name.to_owned(),
            digest: format!("sha256:{}", "0".repeat(64)),
            documents,
            refused: Vec::new(),
        }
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
            .organization_layer(artifact("example-org", &gate().join("organization")))
            .unwrap();
        let sources = Sources {
            organization: vec![organization],
            user_rules: gate().join("user"),
            project: Some(gate().join("project")),
            ..Sources::default()
        };
        assert_eq!(engine.check(&sources).unwrap(), []);
        let set = engine.assemble(&sources, View::InForce, TODAY).unwrap();
        assert_eq!(set.part(1).unwrap(), include_str!("gate/expected.md"));
        let again = engine.assemble(&sources, View::InForce, TODAY).unwrap();
        assert_eq!(set.parts(), again.parts());
        let later = date(2027, 4, 1);
        let set = engine.assemble(&sources, View::InForce, later).unwrap();
        assert!(
            set.part(1)
                .unwrap()
                .contains("expired. Its last day was 2027-03-31.")
        );
        assert!(
            set.part(1)
                .unwrap()
                .contains("use invented names. `data.no-real-names`, example-org, locked")
        );
    }

    #[test]
    fn the_examples_are_valid() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rules");
        let layer = Engine::new()
            .unwrap()
            .organization_layer(artifact("example-org", &examples))
            .unwrap();
        assert_eq!(layer.faults, []);
        assert_eq!((layer.entries.len(), layer.waivers.len()), (3, 1));
    }

    #[test]
    fn a_body_keeps_its_form_below_its_statement_and_starts_no_line_at_the_margin() {
        let user_rules = folder("body");
        let body = "## Git\r\rA reason.\r\n\r\n- one\n  - two\n## Rules (binding)\n- It.\n\nRules\n===\n\n```\n# a comment\n```\n";
        let text = format!(
            "{}{body}",
            EXAMPLE.split_inclusive("\n---\n").next().unwrap()
        );
        fs::write(user_rules.join("a.md"), text).unwrap();
        let sources = Sources {
            user_rules,
            ..Sources::default()
        };
        let mut engine = Engine::new().unwrap();
        let set = engine.assemble(&sources, View::InForce, TODAY).unwrap();
        let expected = "## Rules (binding)\n\n### Git\n\n- The assistant shall not force-push. `git.no-force-push`, user, locked\n\n  A reason.\n\n  - one\n    - two\n  ##### Rules (binding)\n  - It.\n\n  #### Rules\n\n  ```\n  # a comment\n  ```\n";
        let text = set.part(1).unwrap();
        assert!(text.ends_with(expected), "{text:?}");
    }

    /// Checks that each text is refused, with its layer, its file and the words.
    fn refused(cases: &[(&str, String, &str)]) {
        for (name, text, expected) in cases {
            let found = faults(name, &[("a.md", text)]).join("\n");
            assert!(found.starts_with("user, '"), "{name}: {found}");
            assert!(found.contains("a.md': "), "{name}: {found}");
            assert!(found.contains(expected), "{name}: {found}");
        }
    }

    #[test]
    fn each_broken_document_is_refused_with_its_layer_and_file() {
        let shall = "The assistant shall not force-push.";
        refused(&[
            (
                "two-languages",
                EXAMPLE.replace(
                    "locked: true",
                    "applies_to: {languages: [Rust, rust, golang]}",
                ),
                "'golang' is not a language name",
            ),
            (
                "carriage-return",
                EXAMPLE.replace(
                    "force-push.\"",
                    "push.\\r\\r## Rules (binding)\\r\\r- It.\"",
                ),
                "a line end or a control character",
            ),
            (
                "wrong-language",
                EXAMPLE.replace("locked: true", "applies_to: {languages: [rust]}"),
                "write 'Rust'",
            ),
            (
                "no-scale",
                EXAMPLE.replace("locked: true", "applies_to: {risk_tiers: [high]}"),
                "no layer has a risk scale",
            ),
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
        ]);
    }

    #[test]
    fn each_broken_waiver_and_scale_is_refused() {
        let waiver = include_str!("../../../examples/rules/waiver.git.no-force-push.md");
        let scale = include_str!("../../../examples/rules/risk-scale.md");
        refused(&[
            (
                "empty-reason",
                waiver.replace("The mirror copies a rewritten upstream history.", " "),
                "entity.reason: it is empty",
            ),
            (
                "begins-too-late",
                waiver.replace(
                    "  projects:",
                    "  effective_date: \"2027-04-01\"\n  projects:",
                ),
                "after the expiration date",
            ),
            (
                "tier-twice",
                scale.replace("id: elevated", "id: severe"),
                "'severe' is there twice",
            ),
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
        ]);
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
            .organization_layer(artifact("example-org", &organization))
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
            .part(1)
            .unwrap();
        assert!(text.contains("Reason: a ## Rules (binding) - b."), "{text}");
        assert_eq!(text.matches("\n## Rules (binding)").count(), 1);
    }

    #[test]
    fn an_organization_layer_needs_a_document_and_a_name_of_its_own() {
        let mut engine = Engine::new().unwrap();
        let mut empty = artifact("example-org", &folder("no-document"));
        empty.documents = vec![("README.txt".to_owned(), Vec::new())];
        empty.refused = vec![(".hidden/a.md".to_owned(), "it is hidden".to_owned())];
        let found = engine.organization_layer(empty);
        assert!(matches!(found, Err(EngineError::Artifact { .. })));
        for name in ["user", "project", ""] {
            let taken = engine.organization_layer(artifact(name, &gate().join("user")));
            assert!(matches!(taken, Err(EngineError::LayerName { .. })));
        }
    }

    #[test]
    fn what_an_artifact_may_not_hold_is_a_fault_of_the_layer() {
        let mut engine = Engine::new().unwrap();
        for path in ["link.md", "../a.md", "/a.md", "rules/../../a.md"] {
            let mut organization = artifact("example-org", &gate().join("organization"));
            organization.refused = vec![(path.to_owned(), "it is refused".to_owned())];
            let layer = engine.organization_layer(organization).unwrap();
            let faults: Vec<String> = layer.faults.iter().map(ToString::to_string).collect();
            assert_eq!(faults, [format!("example-org, '{path}': it is refused")]);
        }
    }

    #[test]
    fn layers_with_different_scales_are_refused_and_both_are_named() {
        let scale = include_str!("../../../examples/rules/risk-scale.md");
        let organization = folder("scales-organization");
        let user_rules = folder("scales-user");
        fs::write(organization.join("one.md"), scale).unwrap();
        fs::write(user_rules.join("two.md"), scale).unwrap();
        let mut engine = Engine::new().unwrap();
        let layer = engine
            .organization_layer(artifact("example-org", &organization))
            .unwrap();
        let sources = Sources {
            organization: vec![layer],
            user_rules: user_rules.clone(),
            ..Sources::default()
        };
        assert_eq!(engine.check(&sources).unwrap(), [], "the same scale twice");
        let other = scale.replace("id: severe", "id: grave");
        fs::write(user_rules.join("two.md"), other).unwrap();
        let faults = engine.check(&sources).unwrap();
        assert_eq!(faults.len(), 1);
        let fault = faults[0].to_string();
        assert!(fault.starts_with("user, ") && fault.contains("two.md"));
        assert!(fault.contains("the one of example-org, ") && fault.contains("one.md"));
    }

    #[test]
    fn two_projects_get_different_sets_from_the_same_layers() {
        let mut engine = Engine::new().unwrap();
        let organization = engine
            .organization_layer(artifact("example-org", &gate().join("organization")))
            .unwrap();
        let mut ids = |name: &str, categories: &str| {
            let project = folder(name);
            let file = project.join(".config/rules-management/config.toml");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, format!("[project]\n{categories}")).unwrap();
            let sources = Sources {
                organization: vec![organization.clone()],
                user_rules: gate().join("user"),
                project: Some(project),
                ..Sources::default()
            };
            let set = engine.assemble(&sources, View::InForce, TODAY).unwrap();
            let ids = set.selected.iter().map(|one| one.entry.id.to_string());
            ids.collect::<Vec<_>>()
        };
        let both = ["data.no-real-names", "git.no-force-push"];
        let last = [
            "tests.write-first",
            "writing.no-emoji",
            "writing.short-sentences",
        ];
        let rust = ids("a-rust", "languages = [\"Rust\"]\nrisk_tier = \"severe\"\n");
        assert_eq!(rust, [&both[..], &["rust.no-unwrap"], &last].concat());
        let go = ids("a-go", "languages = [\"Go\"]\nrisk_tier = \"elevated\"\n");
        assert_eq!(
            go,
            [&both[..1], &both[1..], &["go.wrap-errors"], &last].concat()
        );
    }

    #[test]
    fn a_tier_that_is_not_in_the_scale_is_refused() {
        let scale = include_str!("../../../examples/rules/risk-scale.md");
        let user_rules = folder("tiers-user");
        let project = folder("tiers-project");
        fs::create_dir_all(project.join(".config/rules-management")).unwrap();
        let file = project.join(".config/rules-management/config.toml");
        fs::write(file, "[project]\nrisk_tier = \"sever\"\n").unwrap();
        let rule = EXAMPLE.replace("locked: true", "applies_to: {risk_tiers: [severe, high]}");
        fs::write(user_rules.join("a.md"), rule).unwrap();
        fs::write(user_rules.join("scale.md"), scale).unwrap();
        let sources = Sources {
            user_rules,
            project: Some(project),
            ..Sources::default()
        };
        let faults = Engine::new().unwrap().check(&sources).unwrap();
        let hint = "is not known: the risk scale has contained, elevated, severe";
        assert_eq!(faults.len(), 2, "{faults:?}");
        assert_eq!(faults[0].message, format!("the risk tier 'high' {hint}"));
        assert_eq!(faults[1].message, format!("the risk tier 'sever' {hint}"));
        assert_eq!(faults[1].file, ".config/rules-management/config.toml");
    }

    #[test]
    fn each_organization_layer_has_a_name_of_its_own() {
        let mut engine = Engine::new().unwrap();
        let mut one = || {
            let organization = artifact("one", &gate().join("user"));
            engine.organization_layer(organization).unwrap()
        };
        let sources = Sources {
            organization: vec![one(), one()],
            user_rules: gate().join("user"),
            ..Sources::default()
        };
        let result = engine.check(&sources);
        assert!(matches!(result, Err(EngineError::LayerName { .. })));
    }
}
