// Writes the demonstration page: runs the built command on invented rules, in a folder of its own
// with its own home, and records what it printed. It fails if the command does not do what the
// text of the page says, so the site is never built with a page that is no longer true.
//
//   node demo/demonstration.mjs PROGRAM OUTPUT.md
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [program, output] = process.argv.slice(2).map((path) => resolve(path));
if (!output) throw new Error("usage: node demo/demonstration.mjs PROGRAM OUTPUT.md");
const examples = join(dirname(fileURLToPath(import.meta.url)), "..", "examples", "rules");

const home = mkdtempSync(join(tmpdir(), "rules-demo-"));
const project = join(home, "mirror");
const userRules = join(home, ".local", "share", "rules-management", "rules");
const projectRules = join(project, ".config", "rules-management", "rules");
const projectFile = join(project, ".config", "rules-management", "config.toml");
// Only these variables, so that nothing of the computer that builds the site reaches the page
const env = {
  PATH: process.env.PATH,
  HOME: home,
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_AUTHOR_NAME: "Example Person",
  GIT_AUTHOR_EMAIL: "person@example.com",
  GIT_COMMITTER_NAME: "Example Person",
  GIT_COMMITTER_EMAIL: "person@example.com",
};

const page = [];
const say = (...paragraphs) => paragraphs.forEach((text) => page.push(text, ""));
const block = (language, text) => say(`\`\`\`\`${language}\n${text.replace(/\n+$/, "")}\n\`\`\`\``);
const clean = (text) => text.replaceAll(`/private${home}`, "~").replaceAll(home, "~");

function check(condition, what) {
  if (!condition) throw new Error(`the command no longer does what the page says: ${what}`);
}

// Runs one command in the project and puts it on the page with all that it printed
function run(args, { status = 0, expect = [], absent = [] } = {}) {
  const result = spawnSync(program, args, { cwd: project, env, encoding: "utf8" });
  const printed = clean(`${result.stdout}${result.stderr}`);
  const line = `rules-management ${args.join(" ")}`;
  check(result.status === status, `${line} ended with ${result.status}, not ${status}:\n${printed}`);
  for (const text of expect) check(printed.includes(text), `${line} does not print "${text}":\n${printed}`);
  for (const text of absent) check(!printed.includes(text), `${line} prints "${text}":\n${printed}`);
  block("sh", line);
  if (printed.trim()) block("text", printed);
  if (status !== 0) say(`Exit code: ${status}.`);
}

function file(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
  say(`The file \`${clean(path)}\`:`);
  block(path.endsWith(".toml") ? "toml" : "markdown", text);
}

function example(name, folder) {
  mkdirSync(folder, { recursive: true });
  copyFileSync(join(examples, name), join(folder, name));
}

const git = (...args) => execFileSync("git", args, { cwd: project, env, encoding: "utf8" });

try {
  mkdirSync(project, { recursive: true });
  git("init", "-q", "-b", "main");

  say(
    `This is a capture from ${new Date().toISOString().slice(0, 10)}. Every result below is what the command printed, on invented rules, in a folder of its own.`,
    "It shows the command line. It does not show the MCP server or the rules of an organization: see [the MCP server](reference/mcp-server.md) and [use the rules of an organization](how-to/use-organization-rules.md).",
  );

  say("## 1. A project with no rules");
  run(["show"], { expect: ["0 rules, 0 preferences"] });

  say("## 2. Rules in two layers", "One person keeps a locked rule, a preference and a risk scale. The project keeps a rule of its own. Each is one file.");
  for (const name of ["git.no-force-push.md", "writing.short-sentences.md", "risk-scale.md"]) example(name, userRules);
  example("rust.no-unwrap.md", projectRules);
  file(join(userRules, "git.no-force-push.md"), readFileSync(join(userRules, "git.no-force-push.md"), "utf8"));
  file(join(projectRules, "rust.no-unwrap.md"), readFileSync(join(projectRules, "rust.no-unwrap.md"), "utf8"));
  say("The project has not said what it is, so its own rule is undecided:");
  run(["show"], { expect: ["`git.no-force-push`, user, locked", "## Undecided", "rust.no-unwrap"] });

  say("## 3. The project says what it is");
  file(projectFile, '[project]\nid = "example-mirror"\nlanguages = ["Rust"]\nforms = ["standalone/backend"]\nrisk_tier = "elevated"\n');
  run(["show"], { expect: ["shall handle each error without unwrap"], absent: ["## Undecided"] });

  say("## 4. A locked rule holds", "The project asks to leave out two entries. The preference goes. The locked rule stays.");
  file(projectFile, `${readFileSync(projectFile, "utf8")}\n[rules]\nexclude = ["writing.short-sentences", "git.no-force-push"]\n`);
  run(["show"], { expect: ["shall not force-push"], absent: ["under 25 words"] });

  say("## 5. A waiver, with a reason, an owner and a last day", "The layer that locked the rule can excuse one project until a day. The project still excludes the rule, so it is now left out.");
  // The last day of the example passes in time, and the lock then holds again. The page sets its own
  const lastDay = new Date(Date.now() + 90 * 86_400_000).toISOString().slice(0, 10);
  const waiver = readFileSync(join(examples, "waiver.git.no-force-push.md"), "utf8").replace(/expiration_date: "[^"]*"/, `expiration_date: "${lastDay}"`);
  file(join(userRules, "waiver.git.no-force-push.md"), waiver);
  run(["show"], { expect: ["The mirror copies a rewritten upstream history."], absent: ["- The assistant shall not force-push."] });

  say("## 6. A fault is found", "This statement is not one sentence with one \"shall\".");
  const faulty = join(projectRules, "docs.plain-words.md");
  file(
    faulty,
    "---\nid: 26b2b810-e702-4916-b48c-fa9fac7bf5fb\ntype: semantic\ncreated: '2027-01-01T00:00:00Z'\nnamespace: semantic/rules\ntitle: \"Plain words\"\nontology:\n  '@type': OntologyReference\n  id: ai-rules\n  version: 0.1.0\nentity:\n  name: \"Plain words\"\n  entity_type: ai-rule\n  rule_id: docs.plain-words\n  statement: \"Please use plain words.\"\n---\n\n# Plain words\n",
  );
  run(["check", "--format", "pretty"], { status: 1, expect: ["docs.plain-words"] });
  rmSync(faulty);

  say("## 7. The text for a session start", "A hook of an assistant runs this at the start of a session.");
  run(["hook", "--format", "pretty"], { expect: ["rules"] });

  say("## 8. A commit names the rules behind it", "With the trailer turned on, `record` adds a digest of the rules to a commit message.");
  git("add", ".");
  const message = join(project, ".git", "COMMIT_EDITMSG");
  writeFileSync(message, "feat: add the mirror\n");
  run(["record", "--git-trailer", ".git/COMMIT_EDITMSG"]);
  const recorded = readFileSync(message, "utf8");
  check(recorded.includes("AI-Rules: sha256:"), `record adds no trailer:\n${recorded}`);
  say("The commit message is now:");
  block("text", recorded);

  const front = '---\ntitle: "The demonstration"\ndescription: "The command at work on invented rules, captured."\n---\n';
  writeFileSync(output, `${front}\n${page.join("\n")}`);
} finally {
  rmSync(home, { recursive: true, force: true });
}
