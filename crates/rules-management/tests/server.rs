//! The server as a client sees it, over standard input and output.

#[cfg(test)]
mod layout;

#[cfg(test)]
mod server {
    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use std::path::{Path, PathBuf};
    use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

    use serde_json::{Value, json};

    const FILE: &str = ".config/rules-management/config.toml";
    const RULES: &str = ".config/rules-management/rules";
    const USER_RULES: &str = ".local/share/rules-management/rules";
    const SCALE: &str = include_str!("../../../examples/rules/risk-scale.md");
    const PREFERENCE: &str = include_str!("../../../examples/rules/writing.short-sentences.md");
    const ID: &str = "writing.short-sentences";

    struct Place {
        home: PathBuf,
        project: PathBuf,
    }

    impl Place {
        /// A project without a project file, and a user with a risk scale.
        fn new(name: &str) -> Self {
            let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join("server")
                .join(name);
            let _ = fs::remove_dir_all(&root);
            let place = Self {
                home: root.join("home"),
                project: root.join("home/work/project"),
            };
            place.write(".git/keep", "");
            place.user("scale.md", SCALE);
            place
        }

        fn write(&self, path: &str, text: &str) {
            write(&self.project.join(path), text);
        }

        fn user(&self, name: &str, text: &str) {
            write(&self.home.join(USER_RULES).join(name), text);
        }

        fn read(&self, path: &str) -> String {
            fs::read_to_string(self.project.join(path)).unwrap()
        }

        fn git(&self, arguments: &[&str]) {
            let mut command = Command::new("git");
            command.current_dir(&self.project).env("HOME", &self.home);
            command
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null");
            let identity = ["-c", "user.name=Ana", "-c", "user.email=ana@example.com"];
            let output = command.args(identity).args(arguments).output().unwrap();
            assert!(output.status.success(), "{arguments:?}: {output:?}");
        }

        fn serve(&self) -> Client {
            self.serve_in(&self.project, &[])
        }

        fn serve_in(&self, folder: &Path, arguments: &[&str]) -> Client {
            let audit = self.home.join("audit.jsonl");
            let writes = ["--allow-writes", "--audit-file", audit.to_str().unwrap()];
            self.start(folder, &[&writes, arguments].concat())
        }

        fn start(&self, folder: &Path, arguments: &[&str]) -> Client {
            let mut command = self.command(folder);
            command.args(["stdio", "--log-level", "off"]);
            command.args(arguments);
            let pipes = command.stdin(Stdio::piped()).stdout(Stdio::piped());
            let mut child = pipes.spawn().unwrap();
            Client {
                input: child.stdin.take(),
                output: BufReader::new(child.stdout.take().unwrap()),
                child,
            }
        }

        fn command(&self, folder: &Path) -> Command {
            let mut command = Command::new(env!("CARGO_BIN_EXE_rules-management"));
            command.current_dir(folder);
            command
                .env("HOME", &self.home)
                .env("GIT_CONFIG_GLOBAL", "/dev/null");
            for name in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"] {
                command.env_remove(name);
            }
            command
        }
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    struct Client {
        child: Child,
        /// Nothing once the client has left.
        input: Option<ChildStdin>,
        output: BufReader<ChildStdout>,
    }

    impl Drop for Client {
        fn drop(&mut self) {
            // The server ends by itself when its input does.
            drop(self.input.take());
            let _ = self.child.wait();
        }
    }

    impl Client {
        fn ask(&mut self, method: &str, mut params: Value) -> Value {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {"elicitation": {"form": {}}},
            });
            let ask = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
            writeln!(self.input.as_mut().unwrap(), "{ask}").unwrap();
            let mut line = String::new();
            self.output.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }

        fn rules(&mut self, uri: &str) -> Value {
            self.ask("resources/read", json!({"uri": uri}))
        }

        fn assembled(&mut self) -> String {
            let answer = self.rules("rules:///assembled");
            let text = &answer["result"]["contents"][0]["text"];
            text.as_str()
                .unwrap_or_else(|| unreachable!("{answer}"))
                .to_owned()
        }

        fn call(&mut self, tool: &str, arguments: &Value) -> Value {
            self.ask("tools/call", json!({"name": tool, "arguments": arguments}))
        }

        /// The text of a tool that asks nothing.
        fn text(&mut self, tool: &str, arguments: &Value) -> String {
            text(&self.call(tool, arguments))
        }

        /// Calls a tool, and answers its one question. Gives the question and the result.
        fn answer(&mut self, tool: &str, arguments: &Value, answer: &Value) -> (Value, Value) {
            let first = self.call(tool, arguments);
            let asked = first["result"]["inputRequests"].as_object();
            let (key, question) = asked
                .unwrap_or_else(|| unreachable!("{first}"))
                .iter()
                .next()
                .unwrap();
            let second = self.ask(
                "tools/call",
                json!({
                    "name": tool,
                    "arguments": arguments,
                    "requestState": first["result"]["requestState"],
                    "inputResponses": {key: answer},
                }),
            );
            (question["params"].clone(), second)
        }
    }

    fn text(answer: &Value) -> String {
        let text = answer["result"]["content"][0]["text"].as_str();
        text.unwrap_or_else(|| unreachable!("{answer}")).to_owned()
    }

    fn accept(content: &Value) -> Value {
        json!({"action": "accept", "content": content})
    }

    /// A preference that asks for a category.
    fn asking(id: &str, category: &str) -> String {
        let text = PREFERENCE.replace(ID, id);
        let (before, after) = text.split_once("  statement:").unwrap();
        format!("{before}  applies_to:\n    {category}\n  statement:{after}")
    }

    fn save(statement: &str) -> Value {
        json!({"layer": "user", "rule_id": "git.small-commits", "action": {"save": {
            "kind": "preference",
            "title": "Small commits",
            "statement": statement,
            "reason": "They are easier to review.",
        }}})
    }

    #[test]
    fn a_rule_of_an_organization_is_served_and_no_tool_can_change_it() {
        let place = Place::new("organization");
        let locked = include_str!("../../../examples/rules/git.no-force-push.md");
        let folder = place.home.join("layout");
        let digest = crate::layout::layout(&folder, &[("git.no-force-push.md", locked)]);
        let mount = format!(
            "[[mount]]\ntype = \"oci\"\nsource = \"~/layout@{digest}\"\ndomain = \"example-org\"\n"
        );
        write(&place.home.join(FILE), &mount);
        let mut client = place.serve();
        let rule = "`git.no-force-push`, example-org, locked";
        assert!(client.assembled().contains(rule));
        let mut change = save("The assistant shall keep each commit small.");
        change["layer"] = json!("example-org");
        let answer = client.call("rules_save_entry", &change);
        assert!(answer["result"]["inputRequests"].is_null(), "{answer}");
        assert!(client.assembled().contains(rule));
    }

    #[test]
    fn without_the_switch_for_writes_no_tool_that_writes_is_listed() {
        let place = Place::new("read-only");
        let names = |client: &mut Client| {
            let list = client.ask("tools/list", json!({}));
            let tools = list["result"]["tools"].as_array().unwrap().iter();
            tools.map(|one| one["name"].clone()).collect::<Vec<_>>()
        };
        let mut reads = place.start(&place.project, &[]);
        assert_eq!(names(&mut reads), ["rules_find_entries"]);
        assert_eq!(names(&mut place.serve()).len(), 3);
    }

    #[test]
    fn the_command_show_prints_what_the_server_serves() {
        let place = Place::new("show");
        place.user("mine.md", PREFERENCE);
        let served = place.serve().assembled();
        let output = place.command(&place.project).arg("show").output().unwrap();
        assert_eq!(String::from_utf8(output.stdout).unwrap(), served);
    }

    #[test]
    fn the_resource_is_listed_and_follows_the_files() {
        let place = Place::new("resource");
        let mut client = place.serve();
        let list = client.ask("resources/list", json!({}));
        assert_eq!(list["result"]["resources"][0]["uri"], "rules:///assembled");
        let list = client.ask("resources/templates/list", json!({}));
        let template = &list["result"]["resourceTemplates"][0]["uriTemplate"];
        assert_eq!(template, "rules:///assembled/{part}");

        assert!(!client.assembled().contains(ID));
        place.user("mine.md", PREFERENCE);
        assert!(client.assembled().contains(ID));
        let missing = client.rules("rules:///assembled/9");
        assert_eq!(missing["error"]["code"], -32602, "{missing}");
        place.user("mine.md", "no rule");
        let refused = client.rules("rules:///assembled");
        assert_eq!(refused["error"]["code"], -32603);
        let kind = refused["error"]["data"]["type"].as_str().unwrap();
        assert!(kind.contains("rules-refused"), "{refused}");
    }

    #[test]
    fn every_entry_is_found_with_the_reason_why_it_is_used_or_not() {
        let place = Place::new("find");
        place.user("mine.md", PREFERENCE);
        place.user("go.md", &asking("go.short", "languages: [Go]"));
        place.user("risk.md", &asking("risk.short", "risk_tiers: [elevated]"));
        place.user(
            "own.md",
            &asking("own.short", "other: {audience: [internal]}"),
        );
        place.user(
            "old.md",
            &PREFERENCE
                .replace(ID, "old.short")
                .replace("  statement:", "  status: retired\n  statement:"),
        );
        place.user("out.md", &PREFERENCE.replace(ID, "out.short"));
        place.write(&format!("{RULES}/near.md"), PREFERENCE);
        place.write(
            FILE,
            "[project]\nlanguages = [\"Rust\"]\n[rules]\nexclude = [\"out.short\"]\n",
        );
        let mut client = place.serve();
        let mut find = |arguments: Value| client.text("rules_find_entries", &arguments);
        let all = find(json!({}));
        for expected in [
            "`writing.short-sentences` (preference, project)",
            "**In force.**",
            "the entry of project is nearer",
            "the project has other languages",
            "Undecided: the project has no risk tier",
            "the project file excludes it",
            "its status is retired",
        ] {
            assert!(all.contains(expected), "{expected}: {all}");
        }
        for (arguments, count) in [
            (json!({"text": "SHORT-sent"}), 2),
            (json!({"rule_id": "go.short"}), 1),
            (json!({"category": "risk_tiers"}), 1),
            (json!({"category": "audience", "value": "Internal"}), 1),
            (json!({"category": "languages", "value": "internal"}), 0),
            (json!({"value": "go"}), 1),
            (json!({"layer": "project"}), 1),
        ] {
            let found = find(arguments.clone());
            assert_eq!(found.matches("- `").count(), count, "{arguments}: {found}");
        }
    }

    #[test]
    fn setup_asks_for_what_is_missing_and_the_rule_is_then_in_force() {
        let place = Place::new("setup");
        place.user("risk.md", &asking("risk.short", "risk_tiers: [elevated]"));
        place.user("go.md", &asking("go.short", "languages: [Go]"));
        place.user(
            "own.md",
            &asking("own.short", "other: {audience: [internal]}"),
        );
        place.user("form.md", &asking("form.short", "forms: [library]"));
        place.write(FILE, "# ours\n[project]\nid = \"example\"\n");
        let mut client = place.serve();
        assert!(!client.assembled().contains("`risk.short`\n"));

        let tool = "rules_configure_project";
        let (asked, _) = client.answer(tool, &json!({}), &json!({"action": "decline"}));
        let fields = &asked["requestedSchema"]["properties"];
        assert_eq!(
            fields["risk_tier"]["oneOf"].as_array().unwrap().len(),
            3,
            "{fields}"
        );
        assert_eq!(
            fields["languages"]["items"]["enum"],
            json!(["Go", "none of these"])
        );
        assert!(fields["other.audience"].is_object() && fields["forms.more"].is_null());
        let (_, left) = client.answer(tool, &json!({}), &accept(&json!({})));
        assert!(text(&left).contains("Nothing was written"));
        assert_eq!(place.read(FILE), "# ours\n[project]\nid = \"example\"\n");

        // An answer that contradicts itself is asked for again, and a language that does not exist is refused.
        let wrong = json!({"languages": ["Go", "none of these"]});
        let (_, again) = client.answer(tool, &json!({}), &accept(&wrong));
        assert_ne!(again["result"]["resultType"], "complete", "{again}");
        let wrong = json!({"languages.more": "Gopherish"});
        let (_, refused) = client.answer(tool, &json!({}), &accept(&wrong));
        assert_eq!(refused["result"]["isError"], true);
        assert!(text(&refused).contains("Gopherish"), "{refused}");

        let good = json!({"risk_tier": "elevated", "languages.more": "Rust, Python", "forms": ["none of these"]});
        let (_, done) = client.answer(tool, &json!({}), &accept(&good));
        assert!(
            text(&done).contains("Entries still undecided: 1."),
            "{done}"
        );
        let file = place.read(FILE);
        assert!(
            file.starts_with("# ours\n[project]\nid = \"example\"\n"),
            "{file}"
        );
        assert!(
            file.contains("risk_tier = \"elevated\"") && file.contains("forms = []"),
            "{file}"
        );
        let found = client.text("rules_find_entries", &json!({"rule_id": "risk.short"}));
        assert!(found.contains("In force"), "{found}");
        assert!(client.assembled().contains("risk.short"));

        let (_, done) = client.answer(
            tool,
            &json!({}),
            &accept(&json!({"other.audience": ["internal"]})),
        );
        assert!(text(&done).contains("audience`: internal"), "{done}");
        let nothing = client.text(tool, &json!({}));
        assert!(nothing.contains("Nothing to ask"), "{nothing}");
    }

    #[test]
    fn an_entry_is_written_only_after_a_yes() {
        let place = Place::new("save");
        let mut client = place.serve();
        let tool = "rules_save_entry";
        let file = place.home.join(USER_RULES).join("git.small-commits.md");
        let one = save("The assistant shall make small commits.");
        let (asked, _) = client.answer(tool, &one, &json!({"action": "decline"}));
        let message = asked["message"].as_str().unwrap();
        assert!(
            message.contains("The assistant shall make small commits."),
            "{message}"
        );
        assert!(message.contains("not binding") && message.contains("every project"));
        assert!(!file.exists());

        let (_, done) = client.answer(tool, &one, &accept(&json!({})));
        assert!(text(&done).contains("**In force.**"), "{done}");
        assert!(client.assembled().contains("make small commits"));
        let first = fs::read_to_string(&file).unwrap();
        // What the document says beyond the entry stays.
        fs::write(&file, first.replacen("---\n", "---\ntags:\n  - mine\n", 1)).unwrap();
        let (asked, _) = client.answer(
            tool,
            &save("The assistant shall make tiny commits."),
            &accept(&json!({})),
        );
        let message = asked["message"].as_str().unwrap();
        assert!(
            message.contains("Before: The assistant shall make small commits."),
            "{message}"
        );
        let second = fs::read_to_string(&file).unwrap();
        let id = first.lines().find(|line| line.starts_with("id:")).unwrap();
        for kept in [id, "- mine", "tiny commits", "modified:"] {
            assert!(second.contains(kept), "{kept}: {second}");
        }

        let retire =
            json!({"layer": "user", "rule_id": "git.small-commits", "action": {"retire": {}}});
        let (asked, done) = client.answer(tool, &retire, &accept(&json!({})));
        assert!(asked["message"].as_str().unwrap().starts_with("Retire"));
        assert!(text(&done).contains("its status is retired"), "{done}");
        assert!(!client.assembled().contains("tiny commits"));
        let again = client.call(tool, &retire);
        assert!(
            text(&again).contains("no active 'git.small-commits'"),
            "{again}"
        );
    }

    #[test]
    fn an_entry_that_is_not_valid_is_refused_before_the_question() {
        let place = Place::new("refuse");
        place.user("git.small-commits.md", "no rule");
        let mut client = place.serve();
        let tool = "rules_save_entry";
        let refused = |answer: &Value, why: &str| {
            assert_eq!(answer["result"]["isError"], true, "{answer}");
            assert!(text(answer).contains(why), "{why}: {answer}");
        };
        refused(
            &client.call(tool, &save("The assistant makes commits.")),
            "one 'shall'",
        );
        refused(
            &client.call(tool, &save("The assistant shall stop.")),
            "is there already",
        );
        let mut wrong = save("The assistant shall stop.");
        wrong["rule_id"] = json!("../../escape");
        refused(&client.call(tool, &wrong), "escape");
        // The scale has no such tier.
        let mut tier = save("The assistant shall stop.");
        tier["rule_id"] = json!("git.other");
        tier["action"]["save"]["applies_to"] =
            json!({"risk_tiers": ["mythical"], "other": {"audience": ["all"]}});
        refused(&client.call(tool, &tier), "mythical");
        // A preference cannot be locked.
        let mut locked = save("The assistant shall stop.");
        locked["rule_id"] = json!("git.other");
        locked["action"]["save"]["locked"] = json!(true);
        refused(&client.call(tool, &locked), "locked");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_does_not_lead_a_change_out_of_the_project() {
        let place = Place::new("link");
        let outside = place.home.join("outside");
        fs::create_dir_all(&outside).unwrap();
        place.write(FILE, "");
        std::os::unix::fs::symlink(&outside, place.project.join(RULES)).unwrap();
        let mut client = place.serve();
        let mut entry = save("The assistant shall stop.");
        entry["layer"] = json!("project");
        let answer = client.call("rules_save_entry", &entry);
        assert_eq!(answer["result"]["isError"], true, "{answer}");
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_the_temporary_file_is_not_followed() {
        let place = Place::new("temporary-link");
        place.user("go.md", &asking("go.short", "languages: [Go]"));
        place.write(FILE, "");
        let outside = place.home.join("outside");
        write(&outside, "precious");
        let planted = place.project.join(format!("{FILE}.rules-management"));
        std::os::unix::fs::symlink(&outside, planted).unwrap();
        let answers = accept(&json!({"languages": ["Go"]}));
        let mut client = place.serve();
        let (_, done) = client.answer("rules_configure_project", &json!({}), &answers);
        assert!(text(&done).contains("Written"), "{done}");
        assert_eq!(fs::read_to_string(&outside).unwrap(), "precious");
        assert!(
            !fs::symlink_metadata(place.project.join(FILE))
                .unwrap()
                .is_symlink()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_keeps_its_rights_and_a_broken_link_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let place = Place::new("rights");
        place.user("go.md", &asking("go.short", "languages: [Go]"));
        place.write(FILE, "");
        let file = place.project.join(FILE);
        fs::set_permissions(&file, PermissionsExt::from_mode(0o660)).unwrap();
        let answers = accept(&json!({"languages": ["Go"]}));
        let mut client = place.serve();
        client.answer("rules_configure_project", &json!({}), &answers);
        assert!(place.read(FILE).contains("Go"));
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o660
        );

        let link = place.home.join(USER_RULES).join("git.small-commits.md");
        std::os::unix::fs::symlink("nowhere", &link).unwrap();
        let answer = client.call("rules_save_entry", &save("The assistant shall stop."));
        assert_eq!(answer["result"]["isError"], true, "{answer}");
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    }

    #[test]
    fn a_personal_entry_cannot_need_the_scale_of_one_project() {
        let place = Place::new("foreign-scale");
        fs::remove_file(place.home.join(USER_RULES).join("scale.md")).unwrap();
        place.write(&format!("{RULES}/scale.md"), SCALE);
        let mut client = place.serve();
        let mut entry = save("The assistant shall stop.");
        entry["action"]["save"]["applies_to"] = json!({"risk_tiers": ["elevated"]});
        let answer = client.call("rules_save_entry", &entry);
        assert_eq!(answer["result"]["isError"], true, "{answer}");
        entry["layer"] = json!("project");
        let (_, done) = client.answer("rules_save_entry", &entry, &accept(&json!({})));
        assert!(text(&done).contains("Written"), "{done}");
    }

    #[test]
    fn a_change_that_was_made_is_reported_also_when_other_rules_have_faults() {
        let place = Place::new("other-faults");
        place.user("broken.md", "no rule");
        let mut client = place.serve();
        let entry = save("The assistant shall stop.");
        let (_, done) = client.answer("rules_save_entry", &entry, &accept(&json!({})));
        assert_eq!(done["result"]["isError"], false, "{done}");
        let text = text(&done);
        assert!(
            text.contains("Written") && text.contains("broken.md"),
            "{text}"
        );
    }

    #[test]
    fn a_change_to_a_project_with_a_trunk_waits_for_its_merge() {
        let place = Place::new("trunk");
        fs::remove_dir_all(place.project.join(".git")).unwrap();
        place.git(&["init", "-q", "-b", "main"]);
        place.user("go.md", &asking("go.short", "languages: [Go]"));
        place.write(FILE, "[project]\nid = \"example\"\n");
        place.git(&["add", "-A"]);
        place.git(&["commit", "-qm", "one"]);
        let arguments = ["--git-trunk", "--git-trunk-ref", "main"];
        let mut client = place.serve_in(&place.project, &arguments);
        let mut entry = save("The assistant shall make small commits.");
        entry["layer"] = json!("project");
        entry["action"]["save"]["kind"] = json!("rule");
        entry["action"]["save"]["locked"] = json!(true);
        entry["action"]["save"]["applies_to"] = json!({"languages": ["Go"]});
        let (asked, done) = client.answer("rules_save_entry", &entry, &accept(&json!({})));
        let message = asked["message"].as_str().unwrap();
        assert!(
            message.contains("rule, binding, locked") && message.contains("languages Go"),
            "{message}"
        );
        assert!(
            message.contains(&format!("File: {RULES}/git.small-commits.md")),
            "{message}"
        );
        assert!(text(&done).contains("after it is merged"), "{done}");
        let answers = accept(&json!({"languages": ["Go"]}));
        let (_, done) = client.answer("rules_configure_project", &json!({}), &answers);
        assert!(text(&done).contains("after it is merged"), "{done}");
        let assembled = client.assembled();
        assert!(assembled.contains("would be added"), "{assembled}");
    }

    #[test]
    fn the_home_folder_is_no_project_to_write_to() {
        let place = Place::new("home");
        let mut client = place.serve_in(&place.home, &[]);
        let answer = client.call("rules_configure_project", &json!({}));
        assert_eq!(answer["result"]["isError"], true);
        assert!(text(&answer).contains("--project"), "{answer}");
        let other = place.project.to_str().unwrap();
        let mut client = place.serve_in(&place.home, &["--project", other]);
        assert!(
            client
                .text("rules_configure_project", &json!({}))
                .contains("Nothing to ask")
        );
    }
}
