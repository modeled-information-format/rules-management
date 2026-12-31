# Evidence supports `ai-rules`, with gaps

**The evidence supports building a new `ai-rules` ontology, but it does not supply all of its content.** An ontology here is a file that defines document types and their fields for MIF, the Modeled Information Format. No type in the 30 published ontologies is defined for an instruction to an AI assistant. Outside sources define most of the parts you need: single statements, strength, severity, topic, language, waivers, status, replacement and identity. "Nearest layer wins, unless a farther layer locked it" has a close precedent in Windows Group Policy, but no source read defines it for single AI rules. Two of your named categories have the weakest support. **No source read uses a project's purpose or its risk tier to filter rules**, so both filters would be your own design, although published value lists exist to adapt. MIF has no lock, strength or layer field, so those would be new too. Fourteen decisions remain that evidence cannot settle; they are at the end.

**How to read this report.** All sources were read on 2026-12-31. Repository citations have the form `path:line`, relative to `/Volumes/zircote/Projects/modeled-information-format/repos/`. `@origin/main` means the file on the remote main branch. "Tested" means a run of `mif-cli` 0.22.0 on scratch files. Paragraphs that start with **Inference** are reasoning, not sourced fact. The other text reports what sources say, or what was not found in them. "Not found" means not found in the pages read; it does not prove absence.

## Corrections that change the starting assumptions

| Earlier assumption | What the evidence shows | Evidence |
| --- | --- | --- |
| Base namespaces start with an underscore, as ontologies ADR-001 says | **Replaced on `origin/main`** by ontologies ADR-006 and MIF ADR-038. Write `semantic/...`, not `_semantic/...`. Neither change is in a release yet. The latest release, MIF 1.9.0, still recommends the underscore. mif-rs 0.22.0 treats both forms as equal. | `ontologies@origin/main:docs/adr/ADR-006-base-type-namespaces-without-underscore.md:153`; `MIF@origin/main:SPECIFICATION.md:1962`; `mif-rs/crates/mif-core/src/namespace.rs:17` |
| All underscores go | `_public`, `_shared`, `_local` and `_system` keep theirs. | `ontologies@origin/main:docs/adr/ADR-006-base-type-namespaces-without-underscore.md:161` |
| enterprise-architecture has a `principle` type | **No `principle` type exists** in any published ontology. The nearest type in shape is `constraint`. | `ontologies/ontologies/enterprise-architecture.ontology.yaml:260` |
| mif-rs 0.22.0 follows the MIF version in the local checkout (1.7.0) | **mif-rs 0.22.0 contains MIF 1.8.0.** The local MIF checkout is behind its remote. MIF 1.9.0 is already released. | `mif-rs/crates/mif-schema/src/schemas/VENDOR.json:2`; `mif-rs/README.md:59`; `MIF/VERSION.json:4` |

## Every candidate concept, with its evidence label

**Supported** means a source defines the concept. **Adapted** means a source defines something close, and the table says what differs. **Proposal** means no source was found. The label covers the concept, not any one name for the field.

| Area | Concept | Values or form | Label | Evidence, and what differs |
| --- | --- | --- | --- | --- |
| Rule | Rule type | One document for each rule | **Adapted** | SBVR, a business-rules standard, defines a rule that people can break ([SBVR §18.1](https://www.omg.org/spec/SBVR/1.5/PDF)). MIF's nearest type is `constraint`, but it binds designs for business capabilities: `ontologies/ontologies/enterprise-architecture.ontology.yaml:260` |
| Rule | Preference type | A separate type, or a weak rule | **Adapted** | Chrome separates mandatory from recommended policies ([Chromium](https://www.chromium.org/administrators/linux-quick-start/)). `constraint` calls soft hardness "a preference": `ontologies/ontologies/enterprise-architecture.ontology.yaml:316`. Neither is a preference type for AI. |
| Rule | Single statement | One sentence, one thought | **Supported** | [INCOSE C5 and R18](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf); GitHub advises "short, self-contained statements" ([GitHub](https://docs.github.com/en/copilot/concepts/prompting/response-customization)) |
| Rule | Direction of the rule (modality) | obligation, prohibition, permission | **Supported** | [ODRL §2.6](https://www.w3.org/TR/odrl-model/); `ontologies/ontologies/enterprise-architecture.ontology.yaml:347` |
| Rule | Strength | must, should, may | **Supported** | [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.txt); used for AI rules by [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format) |
| Rule | Strength, other scale | hard, firm, soft | **Adapted** | `ontologies/ontologies/enterprise-architecture.ontology.yaml:312`. Written for design constraints, not AI rules. |
| Rule | Severity | error, warning, info | **Supported** | [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format). Other tools use other scales, such as [Semgrep](https://docs.semgrep.dev/writing-rules/rule-syntax): `LOW` to `CRITICAL`. |
| Rule | Topic | architecture, security, style, testing, performance, infra, workflow, or any text | **Supported** | [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format); a different list in the [Semgrep Registry](https://docs.semgrep.dev/contributing/contributing-to-semgrep-rules-repository) |
| Rule | Reason | Free text beside the statement | **Supported** | [Backstage](https://backstage.spotify.com/docs/portal/core-features-and-plugins/ai-explorer/rules) `rationale`; [INCOSE A1](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| Rule | Source | Citation or trace | **Supported** | [INCOSE A3](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf); trait `cited`: `ontologies/ontologies/shared-traits.ontology.yaml:520` |
| Rule | Owner | Name, role, contact, department | **Supported** | Trait `owned`: `ontologies/ontologies/shared-traits.ontology.yaml:205` |
| Layers | Layer names | organization, user, project | **Adapted** | [Cursor](https://docs.grok.com/build/agents-window/rules) has team, project and user layers, but the team comes first by default. |
| Layers | Layer as a stored field | A field in each document | **Proposal** | No MIF trait has one. The layer could instead come from where the document was loaded. |
| Layers | Nearest layer wins | Project over farther layers | **Supported** | [AGENTS.md](https://agents.md/); [Junie](https://junie.jetbrains.com/docs/guidelines-and-memory.html); [Cline](https://docs.cline.bot/customization/cline-rules) |
| Layers | Lock | On or off | **Adapted** | [Group Policy "Enforced"](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing) locks a set of settings through its link to a scope, not one rule. Cursor's "Enforce this rule" is per rule, but its normal order is team first. |
| Layers | Two locks on one rule | Farther layer wins | **Adapted** | [CSS §6.1](https://www.w3.org/TR/css-cascade-5/) does this for important style rules. |
| Layers | Waiver record | rule, reason, owner, expiry date | **Supported** | [Rulebound waivers](https://doksanbir.blog/rulebound/docs/rules/waivers) requires all four. |
| Layers | Waiver kind | Waiver, Mitigated | **Adapted** | [Azure exemptions](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/exemption-structure) cover cloud resources, not AI rules. |
| Layers | Waiver that passes a lock | Approved exception | **Adapted** | SBVR's `pre-authorized` level allows exceptions with prior approval ([§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF)). It describes enforcement, not layers. |
| Category | Language filter | A list on the rule | **Supported** | [sextant-mcp](https://kylebastien.github.io/sextant-mcp/rules/authoring/): "Empty = all languages"; [Backstage](https://backstage.spotify.com/docs/portal/core-features-and-plugins/ai-explorer/rules) |
| Category | Language values | GitHub Linguist names, IDs and aliases | **Supported** | [languages.yml](https://raw.githubusercontent.com/github-linguist/linguist/main/lib/linguist/languages.yml), 869 entries |
| Category | Technology filter | A list on the rule | **Supported** | [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format) `stack`, matched against project settings |
| Category | Technology values | Open list | **Supported** | [Backstage tags](https://github.com/backstage/backstage/blob/master/docs/features/software-catalog/descriptor-format.md) are open. No closed general list was found. |
| Category | Purpose filter | Select rules by project purpose | **Proposal** | No precedent found. |
| Category | Purpose values | Form of software, or business domain | **Adapted** | [publiccode.yml](https://github.com/publiccodeyml/publiccode.yml/blob/main/spec/v1/index.rst) describes public-sector repositories; [CycloneDX](https://github.com/CycloneDX/specification/blob/master/schema/bom-1.7.schema.json) describes software components. |
| Category | Risk tier filter | Select rules by project risk | **Proposal** | No precedent found. |
| Category | Risk tier values | low, moderate, high | **Adapted** | [FIPS 199](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.199.pdf) rates the impact of a security breach on US federal systems, not general project risk. |
| Category | "This tier or higher" matching | Ordered comparison | **Proposal** | None of the matching systems read compares ordered values. |
| Category | Project maturity stage | experimental, production, deprecated, and others | **Adapted** | [Backstage lifecycle](https://github.com/backstage/backstage/blob/master/docs/features/software-catalog/descriptor-format.md) describes a component. No use as a rule filter was found. |
| Category | Deployment environment | development, test, staging, production | **Adapted** | [OpenTelemetry](https://github.com/open-telemetry/semantic-conventions/blob/main/docs/resource/deployment-environment.md) describes where a service runs. No use as a rule filter was found. |
| Category | Kind of change | feature, bugfix, refactor | **Supported** | [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format) `change-types` |
| Category | Team | Free list | **Supported** | [Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format) `team` |
| Category | Target AI tool | Tool names, or all | **Supported** | [Rulesync](https://github.com/dyoshikawa/rulesync/blob/main/docs/reference/file-formats.md) `targets`. No published standard list of AI coding tools was found. |
| Category | Regulation | gdpr, eidas, nis2, cra | **Adapted** | [publiccode.yml](https://github.com/publiccodeyml/publiccode.yml/blob/main/spec/v1/vocabularies.rst) lists what software supports. It has no alias for HIPAA, PCI DSS, SOC 2 or the EU AI Act. |
| Category | Data sensitivity | red, amber, green, clear | **Adapted** | [Traffic Light Protocol](https://www.first.org/tlp/) limits sharing. It "is not a formal classification scheme". |
| Category | File path | Path patterns | **Supported** | [Claude Code](https://code.claude.com/docs/en/memory) `paths`. Pattern meaning differs between tools. |
| Matching | AND between categories | All stated categories must match | **Supported** | [Kubernetes selectors](https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/) |
| Matching | OR inside one category | Any listed value matches | **Supported** | Kubernetes `In`; [pre-commit](https://github.com/pre-commit/pre-commit.com/blob/main/sections/advanced.md) `types_or` |
| Matching | Rule names no category | It applies to all projects | **Supported** | [XCCDF §6.2.5](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7275r4.pdf); [coding-context-cli](https://kitproj.github.io/coding-context-cli/reference/file-formats) |
| Matching | Project gives no value | Do not match, or report "could not tell" | **Supported**, but sources disagree | [Kubernetes](https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/) and [CPE](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7698.pdf) differ. See "Missing values are the main trap" below. |
| Matching | Record why a rule was left out | not applicable, not selected, unknown, error | **Supported** | [XCCDF Table 26](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7275r4.pdf) |
| Life and identity | Status | proposed, active, superseded, retired | **Adapted** | `ontologies/ontologies/enterprise-architecture.ontology.yaml:319`. Written for constraints. |
| Life and identity | Status, other list | experimental, production, deprecated | **Supported** | [Backstage](https://backstage.spotify.com/docs/portal/core-features-and-plugins/ai-explorer/rules), on AI rules |
| Life and identity | Valid from, valid until | Dates | **Supported** | MIF core `temporal`, shown in `mif-rs/fixtures/corpus/board/policies/storage-standard-2025.md:11` |
| Life and identity | Replaced everywhere | `supersedes` | **Supported** | `ontologies/ontologies/mif-base.ontology.yaml:123` |
| Life and identity | Replaced by, with a message | New rule, message, dates | **Adapted** | [ESLint](https://eslint.org/docs/latest/extend/rule-deprecation) does this for code-checking rules. |
| Life and identity | Overrides a named rule | A list of rule IDs | **Supported** | [sextant-mcp](https://kylebastien.github.io/sextant-mcp/rules/authoring/) `overrides`. MIF has no such relationship. |
| Life and identity | Conflicts with | `conflicts-with` | **Supported** | `ontologies/ontologies/mif-base.ontology.yaml:135` |
| Life and identity | Document ID | UUID | **Supported** | `MIF/SPECIFICATION.md:2777` |
| Life and identity | Rule ID shared across layers | Stable text ID | **Supported** | [sextant-mcp](https://kylebastien.github.io/sextant-mcp/rules/authoring/) `id`; [SARIF §3.49.3](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| Life and identity | Rule version | Three-part number | **Supported** | Trait `versioned`: `ontologies/ontologies/shared-traits.ontology.yaml:533`. No AI rule schema read has a version on a single rule. |

**Weigh the AI-tool precedents with care.** The richest schemas have little use. On 2026-12-31 Rulebound had 0 stars and was [archived](https://api.github.com/repos/ylcn91/rulebound), and sextant-mcp also had [0 stars](https://api.github.com/repos/KyleBastien/sextant-mcp). They show that a design is possible. They are not standards. The main tools store little more than when a rule applies, a description and sometimes a name.

## Strength, severity and lock are three separate ideas

Strength says how binding a rule is. Severity says how bad a breach is. A lock says who may change the rule. Rulebound keeps the first two apart: `modality` is "How mandatory the rule is" and `severity` is "How serious a violation is" ([Rulebound](https://doksanbir.blog/rulebound/docs/rules/rule-format)). The Rust compiler shows that a lock is separate again. Its `deny` and `forbid` levels both give an error, but only `forbid` cannot be lowered ([rustc](https://doc.rust-lang.org/rustc/lints/levels.html)).

**Sources disagree on strength words.** RFC 2119 treats MUST and SHALL as equal ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.txt)). The 2018 ISO/IEC Directives say: "Do not use 'must' as an alternative for 'shall'" ([Metanorma copy](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html)). They also disagree on permission: ODRL calls it a rule ([ODRL §2.6](https://www.w3.org/TR/odrl-model/)), while SBVR calls it advice and says "No business rule is an advice" ([SBVR §16.1.2](https://www.omg.org/spec/SBVR/1.5/PDF)).

**No standard read defines "preference" as a kind of rule.** ODRL, SBVR and LegalRuleML were all searched for the word. The nearest ideas are SBVR's `guideline` ("suggested, but not enforced"), MIF's soft hardness and Chrome's recommended policies.

**Inference:** the strength should be a field, not something read from the sentence. "Never force-push" is a normal way to state a requirement, but RFC 8174 gives its key words their special meaning only in capitals ([RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.txt)).

**Sources also differ on what "single" means.** INCOSE, a systems engineering body, asks for one thought in each sentence and says to avoid joining words such as "and" and "unless" ([INCOSE](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf)). EARS, a sentence pattern for requirements, allows "one or many system responses" ([EARS](https://alistairmavin.com/ears/)). **Inference:** by the INCOSE test, "Never force-push unless the branch is yours" is a rule plus an exception. JSON Schema cannot reliably count sentences, so a person or a separate check must judge this.

## Locks have good precedent, but rival designs exist

Your choice belongs to one of two families. In the first, one layer wins and a lock can stop that. Group Policy is the closest match: the nearest container wins, unless a higher one is enforced ([Microsoft](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)). In the second, every rule applies and the strictest result wins. Azure Policy, GitHub rulesets and Kubernetes work that way ([GitHub](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)).

LegalRuleML gives the best argument for a lock. It warns that a more specific local rule "might not override a less specific constitutional norm" ([LegalRuleML §4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html)).

Systems place the lock differently. Group Policy puts it on the link between a rule set and a scope. Rust, CSS and XCCDF, a security checklist format, put it on the rule or item. They also react differently: Rust reports an error when code tries to change a locked level, while the CSS and Group Policy pages describe only which value wins.

XCCDF contains a warning for your design. Its lock, `prohibitChanges`, is listed among fields that an extending item can replace ([XCCDF Table 33](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf)). **Inference:** read literally, a nearer layer could switch the lock off. Your assembly rules should say that it cannot.

Assembly standards disagree on order. OSCAL, a NIST format for security controls, can keep the first copy found ([NIST](https://pages.nist.gov/OSCAL/learn/concepts/processing/profile-resolution/)). XCCDF lets the last selection win. **Inference:** the order of layers must be written down, not assumed.

**Waivers most often record a reason.** An expiry date is rarer: among the policy systems read, only Azure has one, and it is optional. Rulebound requires a reason, an owner and an expiry date, and treats an unreadable date as expired ([Rulebound](https://doksanbir.blog/rulebound/docs/rules/waivers)). After expiry, Azure keeps the record but no longer honors it ([Azure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/exemption-structure)).

A lock controls which rules are assembled. It cannot make a model obey them. Claude Code says its instruction files "are not a hard enforcement layer" ([Claude Code](https://code.claude.com/docs/en/memory)).

## Language is easy to define; purpose and risk are not

**Language has the strongest vocabulary.** GitHub Linguist has 869 entries, a unique number for each and a documented way to detect languages from files ([method](https://github.com/github-linguist/linguist/blob/main/docs/how-linguist-works.md)). It has two limits. The number is described as "used internally by GitHub", and no promise of permanence was found. Its repository summary also leaves out data and prose, so a project that is mostly YAML or Markdown may not show its main content. Names differ between systems: C# is `csharp` in one list and `c#` in another.

**Technology has no closed general list.** Package types such as `npm` and `pypi` are well governed, but they name package systems, not frameworks ([purl types](https://github.com/package-url/purl-spec/blob/main/docs/types/types-overview.md)).

**Purpose mixes at least two ideas.** One is the form of the software, such as library or service. The other is the domain it serves, such as healthcare. `application`, `framework` and `library` appear in both CycloneDX and [SPDX](https://github.com/spdx/spdx-3-model/blob/main/model/Software/Vocabularies/SoftwarePurpose.md), which is the strongest agreement found. No list read has "prototype" or "internal tool" as a kind of project.

**No published, general risk tier for software projects was found.** These schemes measure narrower things:

| Scheme | Values | What it measures |
| --- | --- | --- |
| [FIPS 199](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.199.pdf) | low, moderate, high | Impact of a security breach, rated separately for confidentiality, integrity and availability |
| [OpenTelemetry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/service/) `service.criticality` | critical, high, medium, low; other values allowed | How important a running service is |
| [DPV risk extension](https://w3c-cg.github.io/dpv/2.3/risk/) | scales of 3, 5 or 7 levels | Any risk |
| [OWASP ASVS](https://github.com/OWASP/ASVS/blob/v5.0.0_release/5.0/en/0x03-What-is-the-ASVS.md) | L1, L2, L3 | Depth of security checking |
| [EU AI Act](http://publications.europa.eu/resource/celex/32024R1689) | No list of tiers in the law | Legal duties for AI systems |

**Inference:** do not mix impact, assurance and legal category in one scale. Legal categories have conditions and can change, as the [2026 amendment](http://publications.europa.eu/resource/celex/32026R1744) to the AI Act shows. Also keep project stage apart from environment, because "production" has a different meaning in each.

### Missing values are the main trap

The usual pattern is AND between categories and OR inside one. The systems split when the project has not stated a value:

| System | What happens when the target has no value |
| --- | --- |
| [Kubernetes](https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/) | "Is one of" does not match. "Is not one of" **does** match. |
| [OPA](https://github.com/open-policy-agent/opa/blob/main/docs/docs/policy-language.md), a policy engine | Every comparison is undefined, including "not equal". |
| [CPE](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7698.pdf), used with XCCDF | A name with no match is false. A check that cannot be evaluated is an error, kept apart from false. |

**Inference:** a rule that says "not for prototypes" would reach a project with no stated purpose under Kubernetes logic, but not under OPA logic. Keep three cases apart: the rule states no category, the project states no value, and the value is unknown.

## MIF sets firm limits on how to build it

**Names.** The ID `ai-rules` is valid. Type names use lowercase letters, digits and hyphens (`MIF/schema/ontology/ontology.schema.json:16` and `:150`). Relationship names should do the same (`MIF/SPECIFICATION.md:2453`). In the published corpus, do not reuse a name from a parent ontology (`ontologies/docs/reference/ontology-corpus.mdx:244`).

**Base type.** Each type has exactly one base: semantic (declarative knowledge), episodic or procedural (how-to knowledge). A document's `type` must equal it (`MIF/SPECIFICATION.md:456`). MIF names preferences as semantic (`MIF/SPECIFICATION.md:341`). **For rules it gives mixed signals.** Discovery patterns send "should always" to `procedural/patterns` (`ontologies/ontologies/mif-base.ontology.yaml:159`), but MIF's own policy example is semantic (`MIF/examples/semantic/rate-limit-policy.md:3`), as are most rule-like types. Those patterns only suggest; they do not bind.

**Parents.** Extending an ontology brings in its whole chain, with no way to choose parts (`MIF/SPECIFICATION.md:2246`).

| Extend | What comes with it |
| --- | --- |
| mif-base and shared-traits | The traits and four general relationships; no types |
| also mif-generic | Five types, including `technology` |
| engineering-base | All of the above, and ten engineering types, including `policy` and `control` |
| enterprise-architecture | All of the above, 18 legal types and 14 types of its own, including `constraint` |

**Subtypes save little work.** A subtype must repeat every required field of its parent (`MIF/SPECIFICATION.md:1319`). Tested: mif-rs did not pass the parent's fields down.

**Relationships.** `supersedes`, `conflicts-with` and `derived-from` are ready to use. `overrides`, `applies-to` and `exempts` do not exist in any published ontology, also on `origin/main`. An undeclared relationship is an error (tested). **Inference:** `supersedes` means replaced everywhere, so it does not fit "this project's version wins here".

**Traits.** `lifecycle`, `owned`, `reviewed`, `versioned`, `tagged` and `renewable` exist and combined without conflict (tested). Two need care. `lifecycle` has no fixed list of states, so `ai-rules` must set its own (`ontologies/ontologies/shared-traits.ontology.yaml:28`). `cited` makes the `citations` field compulsory, although the specification accepts an empty list (`MIF/SPECIFICATION.md:2163`). **Inference:** the dates in `renewable` and the tags in `tagged` partly repeat MIF core fields, so using both creates two places for one fact.

**Checking.**
- `mif-cli validate` does not check a document against its ontology. It called a document with seven ontology problems valid (tested). Use `ontology check --strict`, or `OntologyCheck` in the library.
- Conditions between fields, such as "a locked rule needs a reason", are not applied at the top of a type (`mif-rs/crates/mif-ontology/src/entity_type.rs:134`). **Inference:** the rules tool must check these itself.
- mif-rs 0.22.0 accepts the MIF 1.9.0 keys `inverse` and `weight` without checking them. **Inference:** use only MIF 1.8.0 keys if the tool must check every key.

**Loading.** mif-rs contains no ontologies. Every parent must be supplied with `ai-rules`, in the bundle's `.mif/ontologies/` or a named folder (`mif-rs/crates/mif-resolve/src/ontologies.rs:14`). Two files with the same ontology ID in one folder are refused (`mif-rs/crates/mif-ontology/src/lib.rs:611`). **Inference:** when layers are merged, only one copy of each ontology may reach the loader.

**Outside vocabularies.** `mappings` can link a type or field to an outside term (`MIF/SPECIFICATION.md:2461`). No published ontology uses it yet. Mappings do not affect any check.

**Negative examples** must be "human-curated, not auto-mined" (`MIF/schema/ontology/ontology.schema.json:197`). **Inference:** an agent can propose them, but you must approve them.

## Claude Code can deliver the rules through a pointer

Your design is a hook that tells the assistant to read a rules resource. **Inference:** it is workable in principle. It was not tested in a running Claude Code; everything here comes from documentation. The right-hand column below is also **inference**.

| Fact | Effect on the design |
| --- | --- |
| The hook that runs at session start supports only `command` and `mcp_tool` types. **At launch, `mcp_tool` hooks are skipped**, also with `--continue` and `--resume`. They do run after `/clear` or compaction ([hooks](https://code.claude.com/docs/en/hooks)). | Use a `command` hook at launch. |
| Each hook text is **capped at 10,000 characters**. Longer text goes to a file, with a preview of up to 2,000 characters, and Claude is not asked to read the file ([hooks](https://code.claude.com/docs/en/hooks)). | Send a short pointer, not the whole rule set. |
| The advice is to write "factual statements rather than imperative system instructions". Text framed as system commands can trigger Claude's defenses against prompt injection ([hooks](https://code.claude.com/docs/en/hooks)). | Prefer "This project's rules are at ..." to "You must read ...". |
| Claude has built-in tools to list and read MCP resources: `ListMcpResourcesTool` and `ReadMcpResourceTool` ([tools](https://code.claude.com/docs/en/tools-reference)). They can be denied by [permissions](https://code.claude.com/docs/en/permissions). | The read can work, but nothing guarantees that the model makes it. |
| Compaction summarizes earlier hook text. Hooks that match `compact` run again ([context window](https://code.claude.com/docs/en/context-window)). | Match `compact`, `clear` and `resume` as well as `startup`. |
| Claude Code 2.1.323 or later supports **protocol revision 2026-07-28**, the current one, and uses it with servers that support it ([MCP](https://code.claude.com/docs/en/mcp)). | The server can target that revision. |
| Under that revision, the resource list must not vary by connection ([resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)). | Put project details in the resource address or a tool argument. |
| **Elicitation**, where a server asks the user for input, works in form and URL modes ([MCP](https://code.claude.com/docs/en/mcp)). Forms must be flat; the only lists allowed are multi-select choices ([elicitation](https://modelcontextprotocol.io/specification/2026-07-28/client/elicitation)). | A form can offer project categories, but not nested ones. |
| The 2026-07-28 revision has no separate elicitation request. The server returns an `InputRequiredResult` and the client tries again with the answers ([changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog)). | Build the question into the call that needs the answer. |
| Updates to one resource are not documented for Claude Code. | Do not rely on live rule updates during a session. |

## Not verified: do not rely on these

| Item | Why it is open |
| --- | --- |
| ISO/IEC Directives Part 2, 9th edition (2021) | Only the 2018 edition was read, from a Metanorma copy. |
| The "singular" wording in ISO/IEC/IEEE 29148:2018, clause 5.2.5 | The text is behind a paywall. |
| ISO 31000, ISO/IEC 27005, DO-178C, IEC 62304, ISO 26262, NIST SP 800-60, ISO/IEC 27001 and 27002 | Not read. |
| Google's "tier 1, tier 2" service tiers | No definition found in the chapters read. |
| Which release will carry MIF ADR-038 and ontologies ADR-006 | Merged but not in a release. |
| Whether mif-rs is moving to MIF 1.9.0 | Only released files and local branch names were seen. |
| Whether MIF's own checker, `okf_validate.py`, passes parent fields to a subtype | Only mif-rs was tested. |
| How `mif-retrieval` treats `inverse` and `weight` | Not checked. |
| How the planned OCI (container image) loader places files | Outside the research. |
| Whether the published corpus checks pass in this environment | The checks were not run. |
| Whether language or risk tier lists exist in other MIF repositories | Only three repositories were read. |
| Whether Claude Code accepts a request for input while reading a resource | Not documented for `resources/read` in the pages read. |
| Whether output size limits for MCP tools also apply to resource reads | The documentation covers tool output only. |
| Kiro steering from organizations and MCP servers | Mentioned, not explained. It is close to your idea and worth a follow-up. |
| Rule options in the Junie IDE plugin; Tessl, PRPM and cursor.directory; Alibaba's OCI type for skills | Pages not opened. |
| Licences for Semgrep's language file and registry, and for Stack Overflow tags | Not checked. |

The search for projects that deliver single rules in OCI images was only two queries. It found none, which is weak evidence.

## Decisions that only you can make

The last column is **inference**: a suggestion that you can reject.

| # | Decision | Options, and what the evidence says | Suggestion |
| --- | --- | --- | --- |
| 1 | One type, or separate rule and preference types? | **One type with a strength field:** MIF's soft hardness treats a preference as a weak constraint. **Two types:** Chrome keeps two policy sets. No standard read defines a preference type. | One type, unless preferences need different fields. |
| 2 | Is a rule semantic or procedural? | **Semantic:** most rule-like types, and MIF's policy example. **Procedural:** MIF's patterns for conventions and "should always". If you choose one type, preferences point to semantic. | Semantic. |
| 3 | Which parents? | **mif-base and shared-traits:** smallest. **Add mif-generic:** gives `technology`. **engineering-base or enterprise-architecture:** bring many unrelated types and reserve their names. | The smallest set that decision 4 allows. |
| 4 | How are categories stored? | **Fields with lists:** a normal MIF mechanism, and used by AI rule tools. **Links to entities:** possible, and need mif-generic for `technology`. MIF prescribes neither. | Fields. |
| 5 | Which strength words? | **must, should, may:** RFC 2119 and Rulebound. **shall, should, may:** ISO Directives. **hard, firm, soft:** MIF, with exception rules built in. | must, should, may, with RFC 2119 named as the source. |
| 6 | Keep severity as well? | **Yes:** Rulebound separates it. **No:** strength alone is simpler, and severity mainly reports breaches. | Leave it out until something reports breaches. |
| 7 | Where does the lock sit, and what happens when a nearer layer tries to change the rule? | **On the rule:** Rust, CSS, XCCDF, Cursor. **On the layer's link to it:** Group Policy. **Reaction:** an error (Rust), or only the winner applied (CSS, Group Policy). | On the rule, with a visible message. |
| 8 | If two layers lock the same rule, which wins? | **Farther:** CSS. Group Policy also stops lower containers overriding an enforced higher policy. No source was found for the nearer lock winning. | Farther. |
| 9 | Can a waiver pass a lock, and who approves it? | **Never:** MIF's hard hardness. **With approval:** MIF's firm hardness, SBVR `pre-authorized`. Azure requires the person who grants it to have rights on the target. **Expiry:** required in Rulebound, optional in Azure. | Only with approval from the locking layer, a reason and an expiry date. |
| 10 | What makes two documents the same rule? | **Opaque stable ID:** SARIF. **Readable ID:** sextant-mcp, Semgrep. **File name or path:** ai-rulez, Rulebound. A MIF UUID identifies a document. | A stable rule ID with a separate name that can change. |
| 11 | What happens when a project has not stated a category? | **Leave the rule out:** Kubernetes "is one of". **Report "could not tell":** CPE and XCCDF. **Ask the user:** XCCDF has a `question` field for tailoring. | Ask, and report anything still unknown. |
| 12 | What does "purpose" mean? | **Form:** CycloneDX, SPDX, publiccode `softwareType`. **Domain:** publiccode `categories`, PyPI `Topic`. **Both:** sources that cover both use separate fields. | Two fields, starting with form. |
| 13 | Which risk scale, who sets it, and does a rule mean "this tier" or "this tier and higher"? | **low, moderate, high:** FIPS 199, best defined, security only. **critical to low:** OpenTelemetry, services only. **Your own:** NIST's AI framework says organizations should define their own risk tolerance where no guidelines exist ([NIST](https://nvlpubs.nist.gov/nistpubs/ai/NIST.AI.100-1.pdf)). No source defines the comparison. | FIPS 199 words with your own definitions, labelled as adapted. |
| 14 | Publish in the MIF corpus, or keep it in this project? | **Corpus:** needs generated files, an index entry and four checks (`ontologies/docs/how-to/add-a-domain-ontology.md:217`). **Project:** MIF needs only an ID and version, and mif-rs loads it from a folder. | Start in the project, but follow the corpus naming rules. |

## Conclusion

The hard part is not the file format. It is the meaning of the parts that nobody has published: what purpose and risk mean for your projects, and when a lock may be passed. Those definitions need your authority, because no citation can supply them.

Decisions 1 to 5 shape the ontology file, and decision 10 decides whether layers can work at all: nearest-wins needs a way to know that two documents are the same rule. Settle those six first. Purpose and risk values can follow, if they are clearly marked as this project's own definitions.
