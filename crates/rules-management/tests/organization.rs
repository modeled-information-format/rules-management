//! Organization layers from OCI artifacts, through the program as a user runs it.
#![cfg(unix)]

#[cfg(test)]
mod layout;

#[cfg(test)]
mod organization {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use crate::layout::layout;

    const LOCKED: &str = include_str!("../../../examples/rules/git.no-force-push.md");
    const FILE: &str = ".config/rules-management/config.toml";
    const CACHE: &str = ".cache/rules-management/artifacts";
    const SOURCE: &str = "registry.example/team/rules";

    /// A home folder, a project in it, and a folder with a stand-in for skopeo.
    struct Place {
        home: PathBuf,
        project: PathBuf,
        /// The digest of the artifact in `layout` of the home folder.
        digest: String,
    }

    impl Place {
        fn new(name: &str) -> Self {
            let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
            let home = root.join("organization").join(name);
            let _ = fs::remove_dir_all(&home);
            let project = home.join("work/project");
            fs::create_dir_all(&project).unwrap();
            fs::create_dir_all(home.join("bin")).unwrap();
            let files = [("rules/git.no-force-push.md", LOCKED), ("README.md", "Hi")];
            let digest = layout(&home.join("layout"), &files);
            let place = Self {
                home,
                project,
                digest,
            };
            let from = place.home.join("layout");
            place.skopeo(&format!("cp -R '{}' \"${{last#oci:}}\"", from.display()));
            place
        }

        /// A stand-in that writes down its arguments, and then does this.
        fn skopeo(&self, then: &str) {
            let program = self.home.join("bin/skopeo");
            let told = self.home.join("told");
            let told = told.display();
            let script =
                format!("#!/bin/sh\necho \"$@\" >> '{told}'\nfor last; do :; done\n{then}\n");
            fs::write(&program, script).unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        }

        /// How often the stand-in was started.
        fn fetches(&self) -> usize {
            let told = fs::read_to_string(self.home.join("told")).unwrap_or_default();
            told.lines().count()
        }

        fn user_file(&self, text: &str) {
            write(&self.home.join(FILE), text);
        }

        /// Names the artifact at this place, with more lines in its table.
        fn mount(&self, source: &str, more: &str) {
            let digest = &self.digest;
            self.user_file(&format!(
                "[[mount]]\ntype = \"oci\"\nsource = \"{source}@{digest}\"\n\
                 domain = \"example-org\"\npath = \"rules\"\n{more}"
            ));
        }

        fn run(&self, arguments: &[&str]) -> Output {
            let mut command = Command::new(env!("CARGO_BIN_EXE_rules-management"));
            command.args(arguments).current_dir(&self.project);
            let path = format!("{}:/usr/bin:/bin", self.home.join("bin").display());
            command.env("HOME", &self.home).env("PATH", path);
            for name in ["CONFIG_HOME", "DATA_HOME", "STATE_HOME", "CACHE_HOME"] {
                command.env_remove(format!("XDG_{name}"));
            }
            command.output().unwrap()
        }

        /// The text of the rules, which has the rule of the organization.
        fn show(&self) -> String {
            let output = self.run(&["show"]);
            assert!(output.status.success(), "{output:?}");
            let text = String::from_utf8(output.stdout).unwrap();
            let rule = "`git.no-force-push`, example-org, locked";
            assert!(text.contains(rule), "{text}");
            text
        }

        /// The type and the detail of the problem that stops `show`.
        fn problem(&self) -> (String, String) {
            let output = self.run(&["show"]);
            assert!(output.stdout.is_empty(), "no rules with a fault");
            let problem: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
            let kind = problem["type"].as_str().unwrap();
            let kind = kind.split('#').nth(1).unwrap().to_owned();
            (kind, problem["detail"].as_str().unwrap().to_owned())
        }
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn a_locked_rule_of_an_artifact_holds_whatever_the_project_says() {
        let place = Place::new("locked");
        place.mount("~/layout", "");
        place.show();
        let exclude = "[rules]\nexclude = [\"git.no-force-push\"]\n";
        write(&place.project.join(FILE), exclude);
        let weaker = LOCKED
            .replace("locked: true", "locked: false")
            .replace("shall not force-push", "shall ask before a force-push");
        let rules = place.project.join(".config/rules-management/rules");
        write(&rules.join("weaker.md"), &weaker);
        assert!(!place.show().contains("shall ask before"));
        assert_eq!(place.fetches(), 0, "a folder needs no fetch");
    }

    #[test]
    fn the_trailer_and_its_log_name_the_artifact() {
        let place = Place::new("trailer");
        place.mount("~/layout", "[git]\ntrailer = true\n");
        let begin = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&place.project)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .status();
        assert!(begin.unwrap().success());
        let message = place.project.join(".git/COMMIT_EDITMSG");
        write(&message, "feat: a start\n");
        let output = place.run(&["record", ".git/COMMIT_EDITMSG"]);
        assert!(output.status.success(), "{output:?}");
        let message = fs::read_to_string(message).unwrap();
        let pointer = format!(" example-org@{}", place.digest);
        assert!(message.contains(&pointer), "{message}");
        let log = ".local/state/rules-management/audit.jsonl";
        let log = fs::read_to_string(place.home.join(log)).unwrap();
        assert!(log.contains(&pointer) && log.contains("git.no-force-push"));
    }

    #[test]
    fn a_hook_that_needs_no_rules_fetches_nothing() {
        let place = Place::new("hooks");
        place.mount(SOURCE, "");
        place.skopeo("exit 1");
        write(&place.project.join("message"), "feat: a start\n");
        let quiet = |arguments: &[&str]| {
            let output = place.run(arguments);
            assert!(output.status.success() && output.stderr.is_empty());
        };
        quiet(&["record", "message"]);
        quiet(&["record-commit"]);
        let begin = ["init", "-q"];
        let commit = [
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "a\n\nAI-Rules: sha256:0",
        ];
        for arguments in [&begin[..], &commit[..]] {
            let status = Command::new("git")
                .args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
                .args(arguments)
                .current_dir(&place.project)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .status();
            assert!(status.unwrap().success());
        }
        quiet(&["record-commit", "--git-trailer"]);
        let log = place.home.join(".local/state/rules-management/audit.jsonl");
        assert!(fs::read_to_string(log).unwrap().contains("sha256:0"));
        assert_eq!(place.fetches(), 0);
    }

    #[test]
    fn no_command_changes_the_artifact() {
        let place = Place::new("unchanged");
        place.mount("~/layout", "");
        let layout = place.home.join("layout");
        let times = || {
            let blobs = fs::read_dir(layout.join("blobs/sha256")).unwrap();
            let files = blobs.map(|one| one.unwrap().path());
            let mut files: Vec<_> = files
                .map(|path| {
                    (
                        path.clone(),
                        fs::metadata(path).unwrap().modified().unwrap(),
                    )
                })
                .collect();
            files.sort();
            files
        };
        let before = times();
        place.show();
        place.run(&["check"]);
        assert_eq!(times(), before);
    }

    #[test]
    fn a_project_file_cannot_name_an_artifact() {
        let place = Place::new("project-file");
        let source = format!("source = \"~/layout@{}\"", place.digest);
        let table = format!("[[mount]]\ntype = \"oci\"\n{source}\ndomain = \"mine\"\n");
        write(&place.project.join(FILE), &table);
        let (kind, detail) = place.problem();
        assert_eq!(kind, "rules-refused");
        assert!(detail.contains("'mount': only the user's file can set it"));
    }

    #[test]
    fn an_artifact_that_is_not_what_the_digest_names_is_refused() {
        let place = Place::new("digest");
        place.mount("~/layout", "");
        for blob in fs::read_dir(place.home.join("layout/blobs/sha256")).unwrap() {
            let path = blob.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            fs::write(&path, text.replace("shall not", "may")).unwrap();
        }
        let (kind, detail) = place.problem();
        assert_eq!(kind, "artifact-refused");
        assert!(detail.contains("'example-org'"), "{detail}");
    }

    #[test]
    fn a_mount_that_is_wrong_or_empty_is_refused_and_not_left_out() {
        let place = Place::new("wrong");
        for (source, more, expected) in [
            ("~/nowhere", "", "artifact-refused"),
            ("~/layout", "kind = \"resources\"\n", "user-file-invalid"),
            ("~/layout", "key = \"\"\n", "organization-layers-invalid"),
            ("~/layout", "key = \"no.pub\"\n", "artifact-refused"),
            ("somewhere", "", "organization-layers-invalid"),
        ] {
            place.mount(source, more);
            assert_eq!(place.problem().0, expected, "{source} {more}");
        }
        place.user_file("[[mount]]\ntype = \"oci\"\nsource = \"./layout\"\ndomain = \"a\"\n");
        assert_eq!(place.problem().0, "organization-layers-invalid");
    }

    #[test]
    fn an_artifact_of_a_registry_is_fetched_once_and_then_needs_no_network() {
        let place = Place::new("registry");
        place.mount(SOURCE, "[registry]\nauth_file = \"~/auth.json\"\n");
        place.show();
        let told = fs::read_to_string(place.home.join("told")).unwrap();
        let auth = place.home.join("auth.json");
        assert!(told.contains(&format!("--authfile {}", auth.display())));
        assert!(told.contains(&format!("docker://{SOURCE}@{}", place.digest)));
        place.skopeo("exit 1");
        place.show();
        assert_eq!(place.fetches(), 1);
        let kept = fs::read_dir(place.home.join(CACHE)).unwrap().count();
        assert_eq!(kept, 1, "nothing else of the fetch stays");
    }

    #[test]
    fn a_damaged_copy_in_the_cache_is_fetched_again() {
        let place = Place::new("damaged");
        place.mount(SOURCE, "");
        place.show();
        let kept = fs::read_dir(place.home.join(CACHE)).unwrap().next();
        let blobs = kept.unwrap().unwrap().path().join("blobs/sha256");
        for blob in fs::read_dir(blobs).unwrap() {
            fs::write(blob.unwrap().path(), "changed").unwrap();
        }
        place.show();
        assert_eq!(place.fetches(), 2);
    }

    #[test]
    fn a_copy_that_was_fetched_without_the_key_does_not_count_as_signed() {
        let place = Place::new("key");
        place.mount(SOURCE, "");
        place.show();
        let key = "-----BEGIN PUBLIC KEY-----\n\
                   MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEaxfR8uEsQkf4vOblY6RA8ncDfYEt\n\
                   6zOg9KE5RdiYwpZP40Li/hp/m47n60p8D54WK84zV2sxXs7LtkBoN79R9Q==\n\
                   -----END PUBLIC KEY-----\n";
        write(&place.home.join("org.pub"), key);
        place.mount(SOURCE, "key = \"~/org.pub\"\n");
        place.skopeo("exit 1");
        let (kind, detail) = place.problem();
        assert_eq!(kind, "artifact-not-fetched", "{detail}");
        assert_eq!(place.fetches(), 2, "skopeo has to check the signature");
    }

    #[test]
    fn an_artifact_that_cannot_be_fetched_stops_the_program() {
        let place = Place::new("offline");
        place.mount(SOURCE, "");
        place.skopeo("exit 1");
        let (kind, detail) = place.problem();
        assert_eq!(kind, "artifact-not-fetched");
        assert!(detail.contains("'example-org'"), "{detail}");
        let other = Place::new("offline-other");
        place.skopeo(&format!(
            "cp -R '{}/layout' \"${{last#oci:}}\"; echo '{{}}' > \"${{last#oci:}}/index.json\"",
            other.home.display()
        ));
        assert_eq!(place.problem().0, "artifact-refused");
        let kept = fs::read_dir(place.home.join(CACHE)).unwrap().count();
        assert_eq!(kept, 0, "what was refused is not kept");
    }
}
