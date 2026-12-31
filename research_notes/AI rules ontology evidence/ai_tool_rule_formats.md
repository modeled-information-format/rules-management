# How AI coding tools model rules, instructions and preferences

Method: every page cited was downloaded and read on **2026-12-31**, so that is the access date for every quote. Text in quotation marks is copied from the source. Markdown emphasis and links inside quotes are removed. "Not documented" means the pages read say nothing about it. It does not prove the feature is absent. Link targets are defined at the end of the file.

Status changes that affect how much weight each tool deserves:

| Tool | Status on 2026-12-31 | Source |
| - | - | - |
| Cursor | `cursor.com/docs/rules` redirects to `docs.grok.com/build/agents-window/rules`. The page calls the product "Grok Build" but keeps `.cursor/rules` and `.mdc`. | [Cursor rules][cursor] |
| Windsurf | `docs.windsurf.com` redirects to Devin docs. `.windsurf/` paths are described as legacy. | [Devin Local][devin-local] |
| Continue | "The `continuedev/continue` repository is no longer actively maintained and is read-only for all users." | [Continue README][cont-readme] |
| Cline | "Cline is joining Replit: new account sign-ups closed on 2026-12-16" (reported by Rulesync; the open-source tools keep working). | [Rulesync README][rs-readme] |
| Gemini CLI | "Free individual access and Google AI Pro / Ultra (Google One) moved to Antigravity CLI on June 18, 2026". Now for enterprise licences and paid keys. | [Gemini CLI README][gem-readme] |
| Project CodeGuard | The rule converter is "retired". Its rule schema survives only in the v1.5.0 docs. | [CodeGuard main][cg-main] |
| Rulebound | Its GitHub repository is archived (last push 2026-05-16, 0 stars). | [GitHub API][rb-repo] |

## 1. What exact fields can a rule have, and what values?

### Takeaway
Mainstream tools store very little: activation (always, path glob, model decision, by hand), a description, and sometimes a name. None of the main tools' rule fields read here includes an owner, version, expiry, risk or strength field. Richer fields appear only in small or third-party projects (see question 4).

### Cited Findings

**Field-by-field table, main tools**

| Tool and file | Field | Type and values | Required | Exact quote | Source |
| - | - | - | - | - | - |
| Claude Code, `.claude/rules/**/*.md` | `paths` | YAML list or comma-separated string of globs | No | "`paths` is the only field Claude Code reads from a rule; any other field is ignored without an error." | [CC memory][cc-mem] |
| Claude Code, `CLAUDE.md` | none | Markdown; `@path` imports, "maximum depth of four hops" | - | "Imported files can recursively import other files, with a maximum depth of four hops." | [CC memory][cc-mem] |
| Claude Code, managed `claudeMd` setting | `claudeMd` | One string holding CLAUDE.md text | No | "string, the text of a CLAUDE.md file" | [CC settings reference][cc-set] |
| Claude Code, auto memory file | `type` | `user`, `feedback`, `project`, `reference` | - | "Claude records the kind as a `type` field in the memory file's frontmatter" | [CC memory][cc-mem] |
| Claude Code, auto memory file | `modified` | ISO 8601 timestamp, written by the tool | - | "Claude Code records the write time in a `modified` frontmatter field as an ISO 8601 timestamp." | [CC memory][cc-mem] |
| AGENTS.md | none | Plain Markdown | - | "Are there required fields? No. AGENTS.md is just standard Markdown." | [agents.md][agentsmd] |
| Cursor, `.cursor/rules/**/*.mdc` | `description` | string | No | "Agent reads the description and pulls the rule in when relevant." | [Cursor rules][cursor] |
| Cursor | `globs` | comma-separated globs | No | "Auto-attached when a matching file is in context." | [Cursor rules][cursor] |
| Cursor | `alwaysApply` | `true` or `false` | No | "Always included. Globs and description are ignored." (for `true`) | [Cursor rules][cursor] |
| Cursor team rule (dashboard) | content; glob; "Enable this rule immediately"; "Enforce this rule" | free text; glob; on/off; on/off | - | "Team Rules are free-form text." and "Team Rules support glob patterns for file-scoped application." | [Cursor rules][cursor] |
| Copilot, `.github/copilot-instructions.md` | none | Markdown | - | Project files "contain Markdown instructions and don't require YAML frontmatter." | [VS Code reference][vsref] |
| Copilot, `*.instructions.md` | `applyTo` | string, comma-separated globs | No in VS Code | "One or more comma-separated glob patterns for matching files. Use `**` for all files. There is no default pattern." | [VS Code reference][vsref] |
| Copilot | `name` | string | No | "Display name in the UI. Defaults to the file name." | [VS Code reference][vsref] |
| Copilot | `description` | string | No | "In Local sessions, the agent can use it to decide whether to load the file on demand." | [VS Code reference][vsref] |
| Copilot | `excludeAgent` | `"code-review"` or `"cloud-agent"` | No | "Use either `"code-review"` or `"cloud-agent"`." | [GitHub repo instructions][gh-repo] |
| Copilot organization instructions | none | One text box | - | "You can write your instructions in any format you prefer." | [GitHub org instructions][gh-org] |
| Devin / Windsurf, `.devin/rules/*.md`, `.windsurf/rules/*.md` | `trigger` | `always_on`, `glob`, `model_decision`, `manual`; the CLI page also lists `agent` | No | "the `trigger` values `always_on`, `manual`, `model_decision`, `agent`, and `glob` all apply" | [Devin rules][devin-rules] |
| Devin / Windsurf | `globs` | glob string | With `trigger: glob` | "When the agent works with files matching `globs`" | [Devin Local][devin-local] |
| Devin / Windsurf | `description` | string | Used by `model_decision` | "When the agent decides the rule's `description` is relevant" | [Devin Local][devin-local] |
| Cline, `.clinerules/`, `.cline/rules/` | `paths` | array of globs; `[]` turns the rule off | No | "Currently, `paths` is the supported conditional." and "`paths: []` means the rule never activates." | [Cline rules][cline] |
| Continue, `.continue/rules/*.md` or YAML | `name` | string | Yes for YAML | "`name` (required for YAML): A display name/title for the rule" | [Continue rules][cont] |
| Continue | `globs` | string or array | No | "When files are provided as context that match this glob pattern, the rule will be included." | [Continue rules][cont] |
| Continue | `regex` | string or array, matched on file **content** | No | "their content matches this regex pattern" | [Continue rules][cont] |
| Continue | `description` | string | No | "Agents may read this description when `alwaysApply` is false" | [Continue rules][cont] |
| Continue | `alwaysApply` | `true`, `false`, unset | No | unset: "Included if no globs exist OR globs exist and match" | [Continue rules][cont] |
| Junie, `.junie/AGENTS.md`, `.junie/rules/*.md` | none documented | Markdown | - | "a standard Markdown file with headings, lists, and plain text" | [Junie guidelines][junie] |
| Gemini CLI, `GEMINI.md` | none documented | Markdown plus `@file.md` imports | - | "importing content from other files using the `@file.md` syntax" | [GEMINI.md docs][gem] |
| Kiro, `.kiro/steering/*.md` | `inclusion` | `always` (default), `fileMatch`, `manual`, `auto` | No | "Kiro CLI V3 supports all four inclusion modes: `always`, `fileMatch`, `manual`, and `auto`." | [Kiro steering][kiro] |
| Kiro | `fileMatchPattern` | string or array of globs | With `fileMatch` | "You can also specify multiple patterns using an array" | [Kiro steering][kiro] |
| Kiro | `name` | string | Yes for `auto` | "Identifier for the steering file. Used for display and matching." | [Kiro steering][kiro] |
| Kiro | `description` | string | Yes for `auto` | "When to include this file. Kiro matches this against your requests." | [Kiro steering][kiro] |

**Notes**
- VS Code: `applyTo` and `description` are independent. "A description is not an additional condition that must match before `applyTo` takes effect." — [VS Code reference][vsref]
- Claude Code strips metadata: "Claude Code removes the frontmatter before loading the rule into context." If the YAML does not parse, it "loads the rule as if it had no `paths`." — [CC memory][cc-mem]
- Cline also fails open: "If frontmatter can't be parsed, Cline fails open. The rule activates". — [Cline rules][cline]
- Kiro has three conventional files that describe the project: `product.md` (purpose, users, goals), `tech.md` (frameworks, constraints), `structure.md` (layout). They are "included in every interaction by default." — [Kiro steering][kiro]

### Inferences
- The shared vocabulary across vendors is four activation modes: always, by path, by model decision from a description, by hand. Names differ but meanings line up.
- Claude Code's "any other field is ignored without an error" means extra metadata in a `.claude/rules` file would be harmless but unused.

### Gaps
- Devin's `agent` trigger value: listed, not explained. The Desktop page lists only four values.
- Junie: the page read covers Junie CLI. The IDE plugin's rule options were NOT VERIFIED. JetBrains AI Assistant is a separate product and its own docs were not read.

## 2. How does each tool scope a rule?

### Takeaway
File path is the only automatic scope that nearly every tool supports. No main tool documents language, technology, project purpose or risk as a scope. Language is approximated with file extensions.

### Cited Findings

| Tool | Always | By path | By model decision | By hand | By folder position | By language field |
| - | - | - | - | - | - | - |
| Claude Code rules | No `paths` | `paths` | No; use skills instead | No | Yes, nested `.claude/rules/` | Not documented |
| AGENTS.md | Yes | No | No | No | Yes | Not documented |
| Cursor | `alwaysApply: true` | `globs` | `description` only | `@`-mention | Nested AGENTS.md | Not documented |
| Copilot | repo-wide file | `applyTo` | VS Code "Local" sessions only | attach file | Nested AGENTS.md | Not documented |
| Devin / Windsurf | `always_on` | `glob` | `model_decision` | `manual` | Yes | Not documented |
| Cline | no frontmatter | `paths` | No | UI toggle on/off | Not documented | Not documented |
| Continue | `alwaysApply: true` | `globs`, `regex` | `description` | Not documented | Not documented | Not documented |
| Junie CLI | Yes | Not documented | Not documented | Not documented | Not documented | Not documented |
| Gemini CLI | Yes | No | No | No | Yes, just-in-time | Not documented |
| Kiro | `always` | `fileMatch` | `auto` | `manual` | Nested AGENTS.md | Not documented |

Sources: [CC memory][cc-mem], [agents.md][agentsmd], [Cursor rules][cursor], [VS Code reference][vsref], [Devin Local][devin-local], [Cline rules][cline], [Continue rules][cont], [Junie guidelines][junie], [GEMINI.md docs][gem], [Kiro steering][kiro].

- What counts as a path match differs:
  - Claude Code: "loads when Claude uses the Read, Write, or Edit tool on a matching file", and does not load after a shell edit such as `sed -i`. — [CC memory][cc-mem]
  - Cline: also uses file paths in your message, open tabs and visible files. — [Cline rules][cline]
- For Claude Code, on-demand guidance is a skill: "For task-specific instructions that don't need to be in context all the time, use skills instead". — [CC memory][cc-mem]
- Devin gives the same advice: "we highly recommend using Skills instead whenever possible." — [Devin rules][devin-rules]
- VS Code separates two ideas: "Scope determines where guidance is available and who shares it. Activation determines when that guidance is included in a request." — [VS Code instructions][vscode]
- Glob semantics are not portable. In Claude Code `*.md` matches "`.md` files anywhere under the base directory"; in Cursor `*.ts` matches "All `.ts` files in the root". — [CC memory][cc-mem]; [Cursor rules][cursor]

### Inferences
- "Filter by language, technology, purpose and risk tier at project level" is not something the main tools do. A server that does it would sit in front of them.
- One glob string can mean different things in different tools, so a stored pattern needs stated semantics.

### Gaps
- None of the main tools documents a project configuration file that lists project categories for selecting rules.

## 3. Precedence, and can an organization lock a rule?

### Takeaway
There is no common order. Cursor puts the team first; GitHub.com chat puts the person first and the organization last; Claude Code concatenates and declares no winner. Only Cursor documents a per-rule lock. Claude Code and Devin protect administrator files as a whole, not single rules.

### Cited Findings

| Tool | Documented order | Exact quote | Lock on instructions? | Source |
| - | - | - | - | - |
| Claude Code | Load order: managed, user, project, local. Files join; no override. | "All discovered files are concatenated into context rather than overriding each other." User and project rules: "Neither set overrides the other: if a user rule and a project rule conflict, Claude may follow either one". | Partly. `claudeMdExcludes` cannot skip the managed file. But "If a developer starts a session with CLAUDE.md loading turned off altogether, that session doesn't load the managed content either." | [CC memory][cc-mem] |
| AGENTS.md | Nearest file wins; chat overrides all | "The closest AGENTS.md to the edited file wins; explicit user chat prompts override everything." | Not documented | [agents.md][agentsmd] |
| Cursor | Team, then project, then user | "Team Rules → Project Rules → User Rules. All applicable rules are merged; earlier sources take precedence when guidance conflicts." | **Yes, per rule.** "When enabled, the rule is required for all team members and cannot be disabled in Customize." Default: "non-enforced Team Rules can be disabled by users." | [Cursor rules][cursor] |
| Copilot Chat on GitHub.com | Personal, then path, repo-wide, agent files, then organization | "The order of precedence, from highest to lowest, is: Personal instructions [...] Organization custom instructions" | Not documented. Organization instructions "are not supported in local client sessions." | [GitHub concepts][gh-con] |
| Copilot CLI, VS Code, Visual Studio | None stated | "combine applicable instruction files without defining a general precedence order" | Not documented | [GitHub concepts][gh-con] |
| Devin / Windsurf | Not stated between levels | "Global rules work alongside project rules — both are loaded and active at the same time." | Yes, as files. System directory `rules/*.md`: "Organization-wide rules applied to every workspace", in a directory "members cannot write to". The table's "Users can override?" column says "No". | [Devin rules][devin-rules]; [Devin controls][devin-ctl] |
| Cline | Workspace over global | "Workspace rules take precedence when they conflict with global rules." | Not documented. "Every rule has a toggle to enable or disable it." | [Cline rules][cline] |
| Continue | Order only | "Rules files are loaded in lexicographical order" | Not documented | [Continue rules][cont] |
| Junie CLI | Project over global | "Project-level guidelines always take precedence over global ones when they conflict." | Not documented | [Junie guidelines][junie] |
| Gemini CLI | More specific over more general | "Content from files lower in this list (more specific) typically overrides or supplements content from files higher up (more general)." | Not for GEMINI.md. Settings only: "the System Overrides file has the final say." | [Gemini config][gem-cfg]; [Gemini enterprise][gem-ent] |
| Kiro | Two pages differ | Steering page: "Kiro will prioritize the workspace steering instructions." Scopes page, steering row: "All scopes merged (not overridden)". | Not documented for steering. Team files are pushed by MDM into the user's own `~/.kiro/steering`. | [Kiro steering][kiro]; [Kiro scopes][kiro-cfg] |

- Vendors separate guidance from enforcement:
  - Claude Code: "CLAUDE.md instructions shape Claude's behavior but are not a hard enforcement layer." Use `permissions.deny`, sandbox settings or hooks for enforcement. — [CC memory][cc-mem]
  - Claude Code best practices: "`CLAUDE.md` is for guidelines, and Claude is allowed to decide a guideline doesn't apply." — [CC best practices][cc-best]
  - Cursor: "AI guidance should not be your only security control." — [Cursor rules][cursor]
  - GitHub: "custom instructions do not guarantee that generated content will comply with a policy." — [GitHub concepts][gh-con]
- Kiro shows a "nearest wins, but never weaker" pattern for its sandbox, not for steering: "An active global policy is the floor; a project can turn it on or tighten it, but cannot weaken it". — [Kiro scopes][kiro-cfg]
- Microsoft APM documents the most complete lock model found (for packages, not single rules). See question 6.

### Inferences
- "Nearest wins, with locks" matches the unlocked behaviour of AGENTS.md, Cline, Junie and Gemini CLI. The lock matches Cursor's "Enforce this rule". It is the opposite of Cursor's default order (team first).
- A lock can control which rules are assembled. It cannot make a model obey them; every vendor above says so.

### Gaps
- Kiro's steering page mentions steering "from Powers, MCP servers, and your organization" but the pages read do not explain organization or MCP-server steering. NOT VERIFIED, and worth a follow-up because it touches this project's idea directly.

## 4. Does any tool model strength, risk tier, technology, purpose, identity, version or expiry?

### Takeaway
Among the main tools, no. The nearest thing to identity is a display `name` in Kiro, Continue and Copilot. Several smaller projects do model these ideas, and they give real precedent for `must/should/may`, severity, stack, category, lifecycle, stable id, override lists and time-limited waivers. No source read uses "risk tier" as a property of a project.

### Cited Findings

**Precedent by concept**

| Concept | Project | Field and values | Exact quote | Source |
| - | - | - | - | - |
| Strength | Rulebound | `modality`: `must`, `should`, `may` (default `should`) | "Controls enforcement behavior (follows RFC 2119)" | [Rulebound format][rb] |
| Strength (writing advice) | Spotify Portal for Backstage | none; wording only | "Normative: uses strong constraints like "must" or "must not", not suggestions" | [Backstage rules][back] |
| Severity | Rulebound | `severity`: `error`, `warning`, `info` | "How serious a violation is" (separate from modality: "How mandatory the rule is") | [Rulebound format][rb] |
| Severity | sextant-mcp | `severity`: `info`, `warn`, `error` (required) | "`error` should block real bugs; `warn` is "fix when convenient"; `info` is informational." | [sextant rules][sx] |
| Priority | ai-rulez | `priority`: `critical`, `high`, `medium`, `low`, `minimal` | "Orders rules in root files; an explicit value is printed as **Priority:**" | [ai-rulez rules][rz] |
| Tier of the rule | CodeGuard v1.5.0 | in the file name | "tier `0` = guidance, `1` = critical" | [CodeGuard v1.5.0][cg] |
| Technology | Rulebound | `stack: [typescript]` | "Rules with `stack` or `scope` arrays are only matched when the project config has overlapping values" | [Rulebound format][rb] |
| Language | Backstage | `activation.languages` | "Programming languages the rule applies to" | [Backstage rules][back] |
| Language | sextant-mcp | `languages` | "Whitelist. Empty = all languages." | [sextant rules][sx] |
| Language | CodeGuard v1.5.0 | `languages` | Required "If `alwaysApply` is false" | [CodeGuard v1.5.0][cg] |
| Language | coding-context-cli | `languages` | "Rules without `languages` are included (generic rules)" | [coding-context-cli][ccc] |
| Discipline | Backstage | `discipline`: `web`, `backend`, `android`, `ios`, `data`, `ml`, `core` (required) | "Area of expertise" | [Backstage rules][back] |
| Project part | Rulebound | `scope: [backend]` | "Project scope filter" | [Rulebound format][rb] |
| Kind of change | Rulebound | `change-types: [feature, bugfix]` | "Change type filter (feature, bugfix, refactor)" | [Rulebound format][rb] |
| Team | Rulebound | `team: [platform]` | "Team name filter" | [Rulebound format][rb] |
| Topic | Rulebound | `category`: architecture, security, style, testing, performance, infra, workflow, or any string | "You can use any string as a category." | [Rulebound format][rb] |
| Topic | sextant-mcp | `category`: complexity, size, duplication, tests, reliability, style, security, docs, or custom (required) | "Built-in enum or `{ custom: "<name>" }`" | [sextant rules][sx] |
| Topic | Backstage | `category`, `type` (both required) | "Topic area: `testing`, `architecture`, `style`, `security`, etc." | [Backstage rules][back] |
| Identity | sextant-mcp | `id` (required) | "Dotted, globally unique. Convention: `<source>.<category>.<short-name>`." | [sextant rules][sx] |
| Identity | Backstage | `id` (optional), example `web.testing.file-structure.test-placement.001` | "Unique identifier (defaults to filename without extension)" | [Backstage rules][back] |
| Identity | Rulebound | derived from path, `security.no-secrets` | "Rule IDs are used for inheritance overrides" | [Rulebound format][rb] |
| Identity | ai-rulez | file name | "The file name is the rule's identity." | [ai-rulez rules][rz] |
| Override | sextant-mcp | `overrides: []` | "Rule ids this rule replaces." | [sextant rules][sx] |
| Off switch | sextant-mcp | `enabled` | "Default `true`. Set `false` for a stub overriding a built-in." | [sextant rules][sx] |
| Reason | Backstage | `rationale` | "Why this rule exists — helps agents explain their reasoning" | [Backstage rules][back] |
| Lifecycle | Backstage | `lifecycle`: `experimental`, `production`, `deprecated` | "(defaults to `production`)" | [Backstage rules][back] |
| Expiry | Rulebound | on a **waiver**, not on the rule: `rule`, `reason`, `owner`, `expires` all required; `check`, `path` optional | "After this date the waiver is inert. Unparseable values are treated as expired." | [Rulebound waivers][rb-w] |
| Target tool | Rulesync, ai-rulez, coding-context-cli | `targets`; `targets`; `agent` | "* = all, or specific tools" (Rulesync) | [Rulesync formats][rs-fmt] |

- No version field on a single rule was found in any schema read. Versions attach to packages or files (APM, Continue config, sextant packs, Git refs). — [APM manifest][apm-man]; [Continue rules][cont]; [sextant packs][sx-pack]
- MCP has a neighbouring concept: a resource can carry `annotations.priority`, "A number from 0.0 to 1.0 indicating the importance of this resource. A value of 1 means "most important" (effectively required)", plus `audience` and `lastModified`. — [MCP resources][mcp-res]

### Inferences
- Rulebound's split of "how mandatory" from "how serious" is the clearest precedent for keeping strength and severity as separate fields.
- "Empty means applies to everything" is a repeated convention (Rulebound, sextant-mcp, coding-context-cli).
- Expiry on an exception, rather than on the rule, is the only expiry precedent found.

### Gaps
- Adoption is low for the richest schemas. On 2026-12-31 the GitHub API showed: Rulebound 0 stars and archived; sextant-mcp 0 stars, last push 2026-07-14; coding-context-cli 4 stars; ai-rulez 188 stars. Treat them as design precedent, not as standards. — [Rulebound repo][rb-repo]; [sextant repo][sx-repo]; [ccc repo][ccc-repo]; [ai-rulez repo][rz-repo]
- Project purpose as a rule filter: no precedent found. Kiro's `product.md` describes purpose as prose only.
- Project risk tier as a rule filter: no precedent found.

## 5. What is documented on rule size, one instruction per rule, or total limits?

### Takeaway
Vendors ask for short, specific, checkable statements, and publish size limits rather than instruction counts. GitHub uses almost the owner's own wording ("short, self-contained statements"). No vendor page read sets one instruction per **file**; the common advice is one topic or concern per file.

### Cited Findings

| Tool | Documented size or limit | Source |
| - | - | - |
| Claude Code | "target under 200 lines per CLAUDE.md file. Longer files consume more context and reduce adherence." | [CC memory][cc-mem] |
| Claude Code | Skips a CLAUDE.md "over 4 MiB". Warning "starts at 40,000 characters per file" with a 200K context window. | [CC memory][cc-mem] |
| Claude Code | On-demand files (path-scoped rules, subfolder files) are cut at 40,000 characters on a 200K window; 150,000 or 200,000 on a 1M window, depending on the model. "Claude receives only the start of it." | [CC memory][cc-mem] |
| Claude Code | Auto memory index: "the first 200 lines or 25KB of `MEMORY.md`, whichever comes first" | [CC memory][cc-mem] |
| Cursor | "Keep rules under 500 lines" and "Split large rules into multiple, composable rules" | [Cursor rules][cursor] |
| Copilot code review | "Limit any single instruction file to a maximum of about 1,000 lines. Beyond this, the quality of responses may deteriorate." Also: "Begin with 10–20 specific instructions". | [Copilot code review][gh-cr] |
| Codex | Stops adding files at "`project_doc_max_bytes` (32 KiB by default)" | [Codex AGENTS.md][codex] |
| Kiro | Warns when one always-included file is "over 40,000 characters", or all together "over 100,000 characters" | [Kiro steering][kiro] |
| Devin | "Rules and AGENTS should be kept as small as possible." No number on the pages read. | [Devin rules][devin-rules] |
| Gemini CLI | Folder scan limited to "200 directories by default". No size limit found on the pages read. | [Gemini config][gem-cfg] |
| Cline, Continue, Junie, AGENTS.md | No numeric limit on the pages read | [Cline][cline], [Continue][cont], [Junie][junie], [agents.md][agentsmd] |

**On single statements**
- GitHub: "most effective when they are short, self-contained statements." — [GitHub concepts][gh-con]
- VS Code: "Use a short statement for each requirement and explain non-obvious constraints." — [VS Code instructions][vscode]
- Claude Code: "Write instructions that are concrete enough to verify". Per file: "Each file should cover one topic". — [CC memory][cc-mem]
- Cline: "One concern per file." and "Include the why." — [Cline rules][cline]
- Devin: "put one rule per file in `.devin/rules/*.md`" — [Devin Local][devin-local]
- Backstage: "Focused: covers one specific concern, not a broad topic" and "Verifiable: a reviewer can objectively check whether code follows the rule". — [Backstage rules][back]
- On conflicts: "if two instructions contradict each other, Claude may pick one arbitrarily." — [CC memory][cc-mem]
- On leaving things out: "Don't duplicate rules enforced by formatters or linters." — [VS Code instructions][vscode]

### Inferences
- One statement per document fits the advice, but an assembled set still counts as one body of context, so total size needs a budget.
- A `rationale` field has support from Cline, VS Code and Backstage, all of which advise recording why.

### Gaps
- No vendor page read states a maximum **number** of instructions a model can follow. Academic work on this was out of scope and not searched.

## 6. Do existing projects assemble rules from shared packages or layers? Is OCI used?

### Takeaway
Yes, several do, mostly from Git with a lock file. Microsoft APM has the strongest layering and governance model ("a child can tighten, never loosen"). OCI is used today for **skills and plugins** (NVIDIA, Alibaba Cloud, Chainguard), but no project was found that distributes single-statement **rules** as OCI artifacts.

### Cited Findings

| Project | Source of shared rules | Metadata per rule | Conflict rule | Lock or pin | Source |
| - | - | - | - | - | - |
| Ruler | Local `.ruler/` folders, or a global `~/.config/ruler` fallback. No remote packages in the README sections read. | None documented; plain `.md` | Concatenates in a fixed order; adds `<!-- Source: <path> -->` "for traceability" | Not documented | [Ruler README][ruler] |
| Rulesync | `sources`: GitHub, any Git remote, npm (experimental) | `root`, `localRoot`, `targets`, `description`, `globs`, plus per-tool blocks | Not checked | "installs it, and updates the appropriate lockfile" | [Rulesync formats][rs-fmt]; [Rulesync sources][rs-src] |
| ai-rulez | `[[includes]]` from Git or a local path | `priority`, `activation`, `paths`, `description`, `targets`, `fallback` | "Your own content always wins", unless `merge_strategy` is `include-override`; `error` stops the build | "A lock file pins remote includes, installed skills and authored content" | [ai-rulez rules][rz]; [includes][rz-inc]; [README][rz-readme] |
| Microsoft APM | Git packages in `apm.yml`; REST registries are experimental | `.instructions.md` with `description`, `applyTo` | "Local primitives always win"; then first declared wins | Commit plus "a SHA-256 hash of every file it wrote, in `apm.lock.yaml`" | [APM README][apm-readme]; [primitives][apm-prim]; [authoring][apm-wp] |
| Cursor plugins | Marketplace imported from a Git repository | `.mdc` fields | As Cursor rules | Not checked. Install setting: "Default Off", "Default On" or "Required" ("cannot be uninstalled") | [Cursor plugins][cur-plug] |
| Devin plugins | Git repository, URL, folder | `trigger` frontmatter | Not documented | `requiredPlugins`, `optionalPlugins`, `forbiddenPlugins` lists | [Devin plugins][devin-plug] |
| Continue | `rules: - uses: owner/name` | `name`, `globs`, and so on | Joined in order | Not documented | [Continue reference][cont-ref] |
| Spotify Portal for Backstage | Scans GitHub organizations for `.claude/rules/*.md`, `rules/*.md`, `rules/*.yaml` | see question 4 | Hand-written `catalog-info.yaml` entries take precedence | Not documented | [Backstage rules][back] |
| coding-context-cli | Local rule files chosen with `-s key=value` selectors | `id`, `name`, `description`, `languages`, `agent`, `task_names` | Not checked | Not checked | [coding-context-cli][ccc] |
| sextant-mcp packs | Vendored packs with `pack.toml` (name, version) | see question 4 | Same id replaces a built-in | "hash-locked so consumers can't silently disable individual rules" | [sextant rules][sx]; [packs][sx-pack] |
| OpenPackage | Own registry and Git, manifest `openpackage.yml` | Not documented in the README | Not checked | Not checked | [OpenPackage README][openpkg] |

**Microsoft APM policy layering (closest match to layers with locks)**
- "A child can tighten, never loosen: allow lists intersect, deny lists union, `enforcement` and `fetch_failure` take the stricter value." — [APM policy guide][apm-pol]
- "Stricter wins (`block` > `warn` > `off`)." "Maximum chain depth is 5; cycles are rejected." — [APM policy schema][apm-sch]
- Three states matter in a merge: omitted or `null` is "no opinion"; a list is added to the parent's; "a child cannot drop a parent entry". — [APM policy schema][apm-sch]
- An administrator file on the machine (`/etc/apm/policy.yml`) sits beneath every other policy: "other sources only tighten it". — [APM policy guide][apm-pol]
- Local bypass exists, so CI is the gate: "a required `apm audit --ci --policy org` check re-runs the policy in CI". — [APM policy guide][apm-pol]
- The policy governs packages, sources and file types. It does not lock the text of one instruction. — [APM policy schema][apm-sch]
- APM and OCI: "No account and no registry required: packages come from git." In the manifest page, `oci` appears only as a package type hint for MCP servers. — [APM README][apm-readme]; [APM manifest][apm-man]

**OCI distribution of agent content**
- NVIDIA: "By packaging each skill as a versioned OCI artifact, teams gain a specific, traceable release to review and approve." The agent retrieves it "using ORAS, check its digest, verify the package signature". Covers "skills, plugins, and other agentic artifacts". — [NVIDIA blog][nvidia]
- Chainguard: pushes `SKILL.md` folders to `skills.cgr.dev` and refers to them by digest. — [Chainguard skills][chainguard]
- Alibaba Cloud: media type `application/vnd.agent.skill.v1+json`. NOT VERIFIED: seen only in a search summary, page not opened. — [Alibaba ACR][alibaba]

**Translating between tools**
- Rulesync shows each tool's activation fields side by side in one file, including Kiro `inclusion`, Devin `trigger`, Cursor `alwaysApply` and Augment `type`. — [Rulesync formats][rs-fmt]
- ai-rulez found that a glob rule leaks when a tool lacks path scoping: "Codex has no rules folder, so `AGENTS.md` carries the scoped rule too, with its scope as a line of text". — [ai-rulez rules][rz]

### Inferences
- Rule sets over OCI look like new ground, but signed, digest-pinned OCI delivery of neighbouring content (skills) is established practice.
- APM's "no opinion" versus "empty list" distinction is directly useful evidence for layered merging.

### Gaps
- The search for OCI-distributed rules was two queries. Absence of evidence is weak here.
- Tessl, PRPM and cursor.directory were not opened. NOT VERIFIED.

## 7. Claude Code: SessionStart hooks, MCP resources, protocol support, elicitation

### Takeaway
A SessionStart hook can add text, but each string is capped at 10,000 characters, and the docs advise factual wording rather than commands. The model can read MCP resources with a built-in tool. Claude Code supports revision 2026-07-28 and both elicitation modes. Per-resource update subscriptions are not documented for Claude Code.

### Cited Findings

**SessionStart hook**

| Point | Quote or fact | Source |
| - | - | - |
| Matchers | `startup`, `resume`, `clear`, `compact`, `fork` | [CC hooks][cc-hooks] |
| Hook types | "Only `type: "command"` and `type: "mcp_tool"` hooks are supported." | [CC hooks][cc-hooks] |
| **MCP tool hooks do not run at launch** | At launch, including `--continue` and `--resume`, SessionStart fires "before the session's MCP servers are available to hooks. Claude Code skips their `mcp_tool` hooks without calling the tool". They do run after `/clear` or compaction. "For anything the session needs at launch, use a `type: "command"` hook". | [CC hooks][cc-hooks] |
| Output fields | `additionalContext`, `initialUserMessage`, `sessionTitle`, `watchPaths`, `reloadSkills`. Plain stdout is also added to context. | [CC hooks][cc-hooks] |
| Placement | Wrapped "in a system reminder", "at the start of the conversation, before the first prompt" | [CC hooks][cc-hooks] |
| Size cap | `additionalContext` and plain stdout "are capped at 10,000 characters". Each string is measured alone, even with several hooks. | [CC hooks][cc-hooks] |
| Over the cap | Saved to a file; replaced by the path and "a preview of up to the first 2,000 characters". "Claude Code doesn't ask Claude to read the file, so keep anything Claude must always see within the cap." | [CC hooks][cc-hooks] |
| **Wording** | "Write the text as factual statements rather than imperative system instructions." "Text framed as out-of-band system commands can trigger Claude's prompt-injection defenses, which causes Claude to surface the text to you instead of treating it as context." | [CC hooks][cc-hooks] |
| Fixed instructions | "For instructions that never change, prefer CLAUDE.md." | [CC hooks][cc-hooks] |
| Compaction | Earlier hook context is "Summarized with the rest of the conversation". Hooks matching `compact` run again and their output is added. | [CC context window][cc-ctx] |
| Cannot block | "No blocking or decision control" | [CC hooks][cc-hooks] |
| Late plugins | "If a plugin finishes loading after the session starts, your prompt can reach Claude without the context from that plugin's hooks." | [CC hooks][cc-hooks] |

- `InstructionsLoaded` reports which CLAUDE.md and rules files loaded and why. It cannot block or change them. — [CC hooks][cc-hooks]

**MCP resources**
- A person can attach one: `@server:protocol://resource/path`. "With `claude -p`, a resource mention stays plain text." — [CC MCP][cc-mcp]
- The model can read one: "Claude Code automatically provides tools to list and read MCP resources when servers support them". — [CC MCP][cc-mcp]
- Tool names: `ListMcpResourcesTool` ("Lists resources exposed by connected MCP servers") and `ReadMcpResourceTool` ("Reads a specific MCP resource by URI"). — [CC tools reference][cc-tools]
- An administrator or user can block reading: "Deny `ReadMcpResourceTool`". — [CC permissions][cc-perm]
- The MCP specification calls resources "application-driven, with host applications determining how to incorporate context". — [MCP resources][mcp-res]
- Server instructions are loaded at session start: "Only tool names and server instructions load at session start". They are cut at 4,096 characters by default. — [CC MCP][cc-mcp]
- MCP tool output limits: default maximum 25,000 tokens, and text over 50,000 characters is saved to a file unless the tool declares `anthropic/maxResultSizeChars`. — [CC MCP][cc-mcp]

**Protocol revisions**

| Question | Finding | Source |
| - | - | - |
| Current MCP revision | "The current protocol version is 2026-07-28." | [MCP versioning][mcp-ver] |
| Supports 2026-07-28? | **Yes.** On v2.1.323 or later Claude Code uses only the v2 client runtime, which "supports MCP protocol revision 2026-07-28." | [CC MCP][cc-mcp] |
| Which connections | "Asks HTTP, stdio, and claude.ai connector servers whether they support revision 2026-07-28 and uses it with those that do." | [CC MCP][cc-mcp] |
| Older revisions | "Other servers connect with the handshake from before that revision." The page names "2025-11-25 and older". No full list of revisions was found. | [CC MCP][cc-mcp] |
| Opt out | `MCP_PROTOCOL_NEGOTIATION=legacy` or `MCP_SDK_GENERATION=v1` | [CC env vars][cc-env] |
| Stdio detail | When the variable is unset, Claude Code "can skip asking a stdio server for 7 days, for example after the server exits when asked." | [CC MCP][cc-mcp] |
| Default for stdio | Changelog: local servers "negotiate protocol version 2026-07-28 by default on every install" (2.1.292) | [CC changelog][cc-log] |

**Subscriptions**
- In 2026-07-28, `subscriptions/listen` replaces `resources/subscribe`. Clients opt in by type, including `resourcesListChanged` and `resourceSubscriptions`. — [MCP changelog][mcp-chg]
- Claude Code documents `list_changed` for tools, prompts and resources, "over a stream it holds open". In an interactive terminal it "fetches the updated list". With `-p` and in the Agent SDK it "refreshes only the tool list". — [CC MCP][cc-mcp]
- **Per-resource updates (`notifications/resources/updated`): not documented.** The strings `resources/subscribe` and `resources/updated` do not occur in the Claude Code MCP, hooks, settings, permissions or changelog pages downloaded.
- "MCP events" is a different, beta feature (v2.1.345 or later) with account and session limits. — [CC MCP][cc-mcp]

**Elicitation**
- Supported: "elicitation dialogs appear automatically when a server requests them." Two modes: form and URL. Added in 2.1.76. — [CC MCP][cc-mcp]; [CC changelog][cc-log]
- Declared capability on 2026-07-28 connections: `elicitation: {form: {}, url: {}}`. The same applies on older revisions for user-configured servers from v2.1.287. claude.ai connectors on older revisions get form mode only. — [CC MCP][cc-mcp]
- `Elicitation` and `ElicitationResult` hooks can answer or decline without a dialog. — [CC hooks][cc-hooks]
- In 2026-07-28 the server no longer sends `elicitation/create` as its own request. It returns an `InputRequiredResult` and the client retries with `inputResponses`. A server may do this on `resources/read` as well. — [MCP changelog][mcp-chg]; [MCP resources][mcp-res]
- Form schemas are "limited to flat objects whose properties are strings, numbers, booleans, or enums. The only array properties allowed are multi-select enums." — [MCP elicitation][mcp-eli]
- Resource lists must not vary by connection: the set "MUST NOT vary per-connection or as a side effect of other requests on the connection." — [MCP resources][mcp-res]
- `resources/read` results must carry `ttlMs` and `cacheScope`. — [MCP changelog][mcp-chg]

### Inferences
- The owner's design (the hook tells the assistant to read a rules resource) is workable: a command hook adds the pointer, then the model calls `ReadMcpResourceTool`. The hook cannot itself call the MCP server at launch.
- The pointer is guidance, so the model might not make the call. The docs do not promise it will.
- The advice against imperative hook text matters: a pointer such as "This project's rules are at rules://..." fits the guidance better than "You must read...".
- Matching `compact`, `clear` and `resume` as well as `startup` would restore the pointer after context is lost.
- A multi-select enum in an elicitation form could cover picking project categories. A nested form could not.
- Because the resource list must not vary per connection, project details probably belong in the resource URI or a tool argument, not in connection state.

### Gaps
- Whether `ReadMcpResourceTool` output follows the 25,000-token or 50,000-character limits: those limits are written for MCP tool output, and resource reads are not mentioned. NOT VERIFIED.
- Whether Claude Code accepts `InputRequiredResult` on `resources/read` (as opposed to `tools/call`): NOT VERIFIED.
- Nothing here was tested against a running Claude Code. All findings come from documentation.

[cc-mem]: https://code.claude.com/docs/en/memory
[cc-hooks]: https://code.claude.com/docs/en/hooks
[cc-mcp]: https://code.claude.com/docs/en/mcp
[cc-set]: https://code.claude.com/docs/en/settings-reference
[cc-env]: https://code.claude.com/docs/en/env-vars
[cc-tools]: https://code.claude.com/docs/en/tools-reference
[cc-perm]: https://code.claude.com/docs/en/permissions
[cc-best]: https://code.claude.com/docs/en/best-practices
[cc-ctx]: https://code.claude.com/docs/en/context-window
[cc-log]: https://code.claude.com/docs/en/changelog
[agentsmd]: https://agents.md/
[cursor]: https://docs.grok.com/build/agents-window/rules
[cur-plug]: https://docs.grok.com/build/agents-window/plugins
[gh-con]: https://docs.github.com/en/copilot/concepts/prompting/response-customization
[gh-org]: https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-organization-instructions
[gh-repo]: https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-repository-instructions
[gh-cr]: https://docs.github.com/en/copilot/tutorials/use-custom-instructions
[vscode]: https://code.visualstudio.com/docs/agent-customization/custom-instructions
[vsref]: https://code.visualstudio.com/docs/agents/reference/custom-instructions-reference
[devin-local]: https://docs.devin.ai/desktop/devin-local/customizations
[devin-rules]: https://docs.devin.ai/cli/extensibility/rules
[devin-ctl]: https://docs.devin.ai/desktop/controls
[devin-plug]: https://docs.devin.ai/cli/extensibility/plugins/overview
[cline]: https://docs.cline.bot/customization/cline-rules
[cont]: https://github.com/continuedev/continue/blob/main/docs/customize/deep-dives/rules.mdx
[cont-ref]: https://github.com/continuedev/continue/blob/main/docs/reference.mdx
[cont-readme]: https://github.com/continuedev/continue/blob/main/README.md
[junie]: https://junie.jetbrains.com/docs/guidelines-and-memory.html
[gem]: https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/gemini-md.md
[gem-cfg]: https://github.com/google-gemini/gemini-cli/blob/main/docs/reference/configuration.md
[gem-ent]: https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/enterprise.md
[gem-readme]: https://github.com/google-gemini/gemini-cli/blob/main/README.md
[kiro]: https://kiro.dev/docs/steering/
[kiro-cfg]: https://kiro.dev/docs/configuration
[codex]: https://learn.chatgpt.com/docs/agent-configuration/agents-md
[ruler]: https://github.com/intellectronica/ruler/blob/main/README.md
[rs-readme]: https://github.com/dyoshikawa/rulesync/blob/main/README.md
[rs-fmt]: https://github.com/dyoshikawa/rulesync/blob/main/docs/reference/file-formats.md
[rs-src]: https://github.com/dyoshikawa/rulesync/blob/main/docs/guide/declarative-sources.md
[rz]: https://goldziher.github.io/ai-rulez/rules/
[rz-inc]: https://goldziher.github.io/ai-rulez/includes/
[rz-readme]: https://github.com/Goldziher/ai-rulez/blob/main/README.md
[rz-repo]: https://api.github.com/repos/Goldziher/ai-rulez
[apm-readme]: https://github.com/microsoft/apm/blob/main/README.md
[apm-pol]: https://microsoft.github.io/apm/enterprise/apm-policy/
[apm-sch]: https://microsoft.github.io/apm/reference/policy-schema/
[apm-man]: https://microsoft.github.io/apm/reference/manifest-schema/
[apm-prim]: https://github.com/microsoft/apm/blob/main/docs/src/content/docs/reference/primitive-types.md
[apm-wp]: https://github.com/microsoft/apm/blob/main/docs/src/content/docs/producer/write-primitives.md
[rb]: https://doksanbir.blog/rulebound/docs/rules/rule-format
[rb-w]: https://doksanbir.blog/rulebound/docs/rules/waivers
[rb-repo]: https://api.github.com/repos/ylcn91/rulebound
[back]: https://backstage.spotify.com/docs/portal/core-features-and-plugins/ai-explorer/rules
[sx]: https://kylebastien.github.io/sextant-mcp/rules/authoring/
[sx-pack]: https://kylebastien.github.io/sextant-mcp/packs/
[sx-repo]: https://api.github.com/repos/KyleBastien/sextant-mcp
[ccc]: https://kitproj.github.io/coding-context-cli/reference/file-formats
[ccc-repo]: https://api.github.com/repos/kitproj/coding-context-cli
[cg]: https://github.com/cosai-oasis/project-codeguard/blob/v1.5.0/docs/custom-rules.md
[cg-main]: https://github.com/cosai-oasis/project-codeguard/blob/main/docs/custom-rules.md
[openpkg]: https://github.com/enulus/OpenPackage/blob/main/README.md
[nvidia]: https://developer.nvidia.com/blog/making-agentic-artifact-distribution-more-secure-with-verifiable-oci-packaged-skills/
[chainguard]: https://www.chainguard.dev/docs/chainguard/agent-skills/skills-registry
[alibaba]: https://help.aliyun.com/en/acr/user-guide/pushing-and-pulling-skill-products/
[mcp-ver]: https://modelcontextprotocol.io/docs/2026-07-28/learn/versioning
[mcp-chg]: https://modelcontextprotocol.io/specification/2026-07-28/changelog
[mcp-res]: https://modelcontextprotocol.io/specification/2026-07-28/server/resources
[mcp-eli]: https://modelcontextprotocol.io/specification/2026-07-28/client/elicitation
