# How established standards and policy systems model a single rule or preference

**Reading guide.** Every source was downloaded and read on **2026-12-31**; that is the access date for every row. Text in curly quotes “…” is verbatim (line breaks and bullets joined; “…” inside a quote marks a cut). Field names and values are in `code`. "Inferences" are mine, not the sources'. "NOT VERIFIED" means the authoritative text could not be read.

**Source status that affects trust**

| Source | Version read | Caution |
|---|---|---|
| ISO/IEC Directives Part 2 | 8th edition (2018), in a copy published by Metanorma | iso.org, iec.ch and ANSI refused automated access (HTTP 403). The current 9th edition (2021) text is **NOT VERIFIED**. |
| ISO/IEC/IEEE 29148:2018 | 14-page free sample only | The text of clause 5.2.5 is paywalled: **NOT VERIFIED**. |
| INCOSE Guide to Writing Requirements | Official v4 summary sheet | The full guide was not read. |
| OSCAL profile resolution | NIST web specification | It calls itself a draft: “this specification is currently a work in progress and is subject to change” ([NIST, Notice of Draft Status](https://pages.nist.gov/OSCAL/learn/concepts/processing/profile-resolution/)). Field lists were checked against the OSCAL metaschema, schema-version 1.2.3. |
| XCCDF | 1.2, NIST IR 7275 Rev. 4, updated March 2012 | Read as text extracted from the PDF. |
| Vendor documentation (ESLint, Semgrep, Microsoft, GitHub, Google, Kubernetes, OPA) | Live pages | These can change without a version number. |

## 1. Rule kinds: how do ODRL, SBVR and LegalRuleML define a rule, its strength and its conflicts? Do any separate a rule from a preference?

### Takeaway
All three separate *obligation*, *prohibition* and *permission*, but they put "strength" in different places: ODRL has no strength field, SBVR uses an enforcement level (which includes a non-enforced `guideline`), and LegalRuleML uses strict or defeasible strength. None of the three defines a "preference" as a kind of rule. The clearest rule-versus-preference split found anywhere in this research is Chrome's mandatory and recommended policies (section 4).

### Cited Findings

**W3C ODRL 2.2** (W3C Recommendation, 15 February 2018)

| Concept | Exact names and values | Quoted evidence | Source |
|---|---|---|---|
| Rule kinds | `Permission`, `Prohibition`, `Duty`, all subclasses of `Rule` | “The Rule class is the parent of the Permission, Prohibition, and Duty classes.” | [ODRL IM §2.6](https://www.w3.org/TR/odrl-model/) |
| Permission | `permission` | “A Permission allows an action, with all refinements satisfied, to be exercised on an Asset if all constraints are satisfied and if all duties are fulfilled.” | [§2.6.1](https://www.w3.org/TR/odrl-model/) |
| Prohibition | `prohibition` | “A Prohibition disallows an action, with all refinements satisfied, to be exercised on an Asset if all constraints are satisfied.” | [§2.6.2](https://www.w3.org/TR/odrl-model/) |
| Duty | `Duty` class, reached by `obligation` (from a Policy) or `duty` (from a Permission) | “A Duty is the obligation to exercise an action, with all refinements satisfied.” | [§2.6.3](https://www.w3.org/TR/odrl-model/) |
| Rule fields | `action` (exactly 1), `relation` (e.g. `target`), `function` (e.g. `assigner`, `assignee`), `failure`, `constraint`, `uid` | “A Rule MUST have one action property value of type Action.” | [§2.6](https://www.w3.org/TR/odrl-model/) |
| Breach handling | `remedy` (Prohibition), `consequence` (Duty) | “The remedy property expresses an agreed Duty that MUST be fulfilled in case that a Prohibition has been infringed by being exercised.” | [§2.6.7](https://www.w3.org/TR/odrl-model/) |
| Conflict strategy | `conflict` = `perm`, `prohibit`, `invalid` | “perm: the Permissions MUST override the Prohibitions”; “prohibit: the Prohibitions MUST override the Permissions”; “invalid: the entire Policy MUST be void if any conflict is detected” | [§2.10](https://www.w3.org/TR/odrl-model/) |
| Conflict default | `invalid` | “If the conflict property is not explicitly set, the default of invalid will be used.” | [§2.10](https://www.w3.org/TR/odrl-model/) |
| Conflicting strategies after a merge | Whole policy void | “If a Policy has multiple conflict property values (for example, after a Policy merge or inheritance) and there are conflicting Rules then the entire Policy MUST be void.” | [§2.10](https://www.w3.org/TR/odrl-model/) |
| Inheritance | `inheritFrom`, zero to many parents | “ODRL supports an inheritance mechanism in which a (child) Policy may inherit all the atomic Rules of one or more (parent) Policies.” | [§2.9](https://www.w3.org/TR/odrl-model/) |
| Inheritance limits | Any depth, never circular | “Inheritance can be to any depth.”; “Inheritance MUST NOT be circular.” | [§2.9](https://www.w3.org/TR/odrl-model/) |
| Replacement (policy level, not rule level) | `dc:replaces`, `dc:isReplacedBy`; also `dc:creator`, `dc:description`, `dc:issued`, `dc:modified`, `dc:coverage` | “If a Policy has the dc:isReplacedBy property, then a processor MUST consider the first Policy void and MUST retrieve and process the identified Policy.” | [§2.8](https://www.w3.org/TR/odrl-model/) |
| "Preference" | Used only for the conflict strategy | “Prohibitions take preference over permissions.” | [ODRL Vocabulary §3.18.4](https://www.w3.org/TR/odrl-vocab/) |

**OMG SBVR 1.5** (formal/2019-10-02, October 2019). SBVR 1.5 uses "behavioral" and "definitional"; "operative" and "structural" are listed as synonyms.

| Concept | Exact names and values | Quoted evidence | Source |
|---|---|---|---|
| Structural rule | `definitional rule` (synonym `structural rule`) | “rule that necessitates a given state of affairs” | [SBVR §17.1.2](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Operative rule | `behavioral business rule` (synonym `operative business rule`) | “business rule that obligates a given state of affairs” | [§18.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Can it be broken? | Behavioral yes, definitional no | “In the former case, people can still potentially violate or ignore the rule” | [§16.1.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Not a rule | `advice` (of permission or possibility) | “a rule always potentially removes some degree of freedom, an advice always confirms or reminds that some degree of freedom does exist or is allowed” | [§16.1.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Rule and advice are disjoint | | “No business rule is an advice.” | [§16.1.2](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Enforcement level | `enforcement level` (synonym `level of enforcement`) | “position in a graded or ordered scale of values that specifies the severity of action imposed in order to put or keep a behavioral business rule in force” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 1 | `strict` | “strictly enforced (If you violate the rule, you cannot escape the penalty.)” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 2 | `deferred` | “deferred enforcement (Strictly enforced, but enforcement may be delayed” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 3 | `pre-authorized` | “pre-authorized override (Enforced, but exceptions allowed, with prior approval for actors with before-the-fact override authorization.)” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 4 | `post-justified` | “post-justified override (If not approved after the fact, you may be subject to sanction or other consequences.)” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 5 | `override` | “override with explanation (Comment must be provided when the violation occurs.)” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Level 6 | `guideline` | “guideline (suggested, but not enforced.)” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Status of that list | An example set, not a closed list | “An example set of levels of enforcement, based on [BMM]” | [§18.1.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Conflicts | The author must word rules to avoid them | “Conflicts must be resolved by proper specification, including cases where exceptions are intended” | [§16.3.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Exceptions | Must be explicit | “Exceptions to elements of guidance must be accommodated explicitly” | [§16.3.2](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Conflicts between separate rule sets | Out of scope | “They cannot exist across two or more bodies of shared guidance.” | [§16.3.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| Default when no rule applies | Allowed | “anything that is not expressly prohibited is assumed permitted” | [§16.4.1](https://www.omg.org/spec/SBVR/1.5/PDF) |

**OASIS LegalRuleML 1.0** (OASIS Standard, 30 August 2021)

| Concept | Exact names and values | Quoted evidence | Source |
|---|---|---|---|
| Statement kinds | `PrescriptiveStatement`, `ConstitutiveStatement` (also `OverrideStatement`, `PenaltyStatement`, `ReparationStatement`, `FactualStatement`) | “a Legal Statement which prescribes behaviors, e.g. with Permissions, Obligations, or Prohibitions on states, actions, or courses of actions”; “a Legal Statement that defines concepts and does not prescribe behaviors” | [LegalRuleML §3.4](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Deontic operators | `Obligation`, `Prohibition`, `Permission`, `Right` | “The operators of Obligation, Prohibition and Permission are typically considered the basic ones, but further refinements are possible” | [§4.2.3.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Prohibition is a negated obligation | `[FOR]p equiv [OBL]-p` | “a Prohibition can be understood as Obligation of the negation” | [§4.2.3.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Permission as exception | Weak and strong permission | “a strong Permission is an exception or derogation of the Obligation or Prohibition to the contrary” | [§3.4](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Strength | `hasStrength`, `appliesStrength`; `StrictStrength`, `DefeasibleStrength`, `Defeater` | “Strength: the quality of a Legal Rule to resist or not to resist a rebuttal.” | [§3.4, §4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Defeasible | `DefeasibleStrength` | “an indication that, in the absence of information to the contrary and where the antecedent of a Legal Rule holds, the conclusion of the Legal Rule holds” | [§3.4](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Strength can depend on context | `Context` or `hasStrength` | “localizes the strength of a rule, while the” … “block in effect relates the strength to the rule in all contexts” | [§4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Override | `<lrml:Override over="#cs2" under="#cs1"/>` | “an indication that a Legal Rule takes precedence over another Legal Rule” | [§3.4, §4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Known ways to settle conflicts | Specificity, salience, preference relation | “Different methods to solve conflicts have been proposed: specificity, salience, and preference relation.” | [§4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| "Most specific wins" is not always right | Lex specialis against lex superior | “a more specific article from a local council regulation might not override a less specific constitutional norm” | [§4.2.1](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |
| Lifecycle in time | `forStatus` (e.g. `Efficacious`, `InForce`), `hasStatusDevelopment` (e.g. `Starts`) | “a pair of Time with a qualification, which consists of a Legal Status and a Status Development” | [§3.4, §4.3.5](https://docs.oasis-open.org/legalruleml/legalruleml-core-spec/v1.0/os/legalruleml-core-spec-v1.0-os.html) |

**Rule versus preference.** I searched the full text of all three specifications for "preference". It appears only as the ODRL conflict strategy, as the LegalRuleML "preference relation" between two rules, and as SBVR "designation preferences" (which word to use for a concept).

### Inferences
- ODRL, SBVR and LegalRuleML agree on obligation, prohibition and permission. SBVR treats a permission as *advice*, not a rule. ODRL treats it as a Rule. **This is a direct disagreement.**
- SBVR's `guideline` level and LegalRuleML's defeasible strength are the nearest matches to "preference" in these three. Neither source uses that word for them.
- SBVR's scale mixes two ideas: how strict a rule is, and what someone must do to get past it (approval before, approval after, or a comment).
- LegalRuleML's council-against-constitution example is the same shape as "nearest wins, unless a farther layer has locked the rule". It argues that nearness alone is not enough.

### Gaps
- The Business Motivation Model, which SBVR cites for its enforcement levels, was not read.
- LegalRuleML's status list was seen only in examples. I did not confirm a closed list.

## 2. Strength words: BCP 14, ISO/IEC Directives Part 2, and severity levels in tools

### Takeaway
BCP 14 and the ISO Directives have matching tiers (requirement, recommendation, permission), but they clash on the word "must". Tool "severity" is a different idea from strength: it says how a breach is reported, and most scales do not say whether a rule can be overridden. Rust is the exception, because `forbid` adds "cannot be lowered" to `deny`.

### Cited Findings

**RFC 2119 and RFC 8174 (BCP 14)**

| Word | Quoted meaning | Source |
|---|---|---|
| `MUST` (`REQUIRED`, `SHALL`) | “mean that the definition is an absolute requirement of the specification” | [RFC 2119 §1](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| `MUST NOT` (`SHALL NOT`) | “mean that the definition is an absolute prohibition of the specification” | [§2](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| `SHOULD` (`RECOMMENDED`) | “there may exist valid reasons in particular circumstances to ignore a particular item, but the full implications must be understood and carefully weighed before choosing a different course” | [§3](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| `SHOULD NOT` (`NOT RECOMMENDED`) | “there may exist valid reasons in particular circumstances when the particular behavior is acceptable or even useful” | [§4](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| `MAY` (`OPTIONAL`) | “mean that an item is truly optional” | [§5](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| Use sparingly | “Imperatives of the type defined in this memo must be used with care and sparingly.” | [§6](https://www.rfc-editor.org/rfc/rfc2119.txt) |
| Capitals only | “The words have the meanings specified herein only when they are in all capitals.” | [RFC 8174 §2](https://www.rfc-editor.org/rfc/rfc8174.txt) |
| Keywords are optional | “normative text does not require the use of these key words” | [RFC 8174 §2](https://www.rfc-editor.org/rfc/rfc8174.txt) |

RFC 8174 also adds `NOT RECOMMENDED` to the standard sentence that lists the key words; the RFC 2119 sentence leaves it out ([RFC 8174 §2](https://www.rfc-editor.org/rfc/rfc8174.txt)).

**ISO/IEC Directives Part 2, 8th edition (2018), Metanorma copy**

| Provision | Verbal form | Quoted definition or rule | Source |
|---|---|---|---|
| Requirement | `shall` / `shall not` | “expression, in the content of a document (3.1.1), that conveys objectively verifiable criteria to be fulfilled and from which no deviation is permitted if conformance with the document is to be claimed” | [§3.3.3, Table 3](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| Recommendation | `should` / `should not` | “expression, in the content of a document (3.1.1), that conveys a suggested possible choice or course of action deemed to be particularly suitable without necessarily mentioning or excluding others” | [§3.3.4, Table 4](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| Negative recommendation | `should not` | “a suggested possible choice or course of action is not preferred but it is not prohibited” | [§3.3.4 Note 2](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| Permission | `may` / `may not` | “expression, in the content of a document (3.1.1), that conveys consent or liberty (or opportunity) to do something” | [§3.3.5, Table 5](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| Possibility and capability | `can` / `cannot` | “whereas “can” refers to the ability of a user of the document or to a possibility open to him/her” | [Table 5 note, Table 6](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| External constraint | `must` | “External constraints are not requirements of the document.” | [§7.6, Table 7](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| "Must" is not "shall" | | “Do not use “must” as an alternative for “shall”.” | [Table 3](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |
| Commands count as requirements | Imperative mood | “The imperative mood is frequently used in English to express requirements in procedures or test methods.” | [Table 3](https://metanorma.github.io/mn-samples-iso/documents/directives/part2/document.html) |

**Severity levels in tools**

| Tool | Field | Exact values | Quoted evidence | Source |
|---|---|---|---|---|
| ESLint | severity in `rules` | `"off"`/`0`, `"warn"`/`1`, `"error"`/`2` | “turn the rule on as a warning (doesn’t affect exit code)”; “turn the rule on as an error (exit code is 1 when triggered)” | [ESLint, Rule Severities](https://eslint.org/docs/latest/use/configure/rules) |
| ESLint | `meta.type` (kind, not severity) | `"problem"`, `"suggestion"`, `"layout"` | “The rule is identifying something that could be done in a better way but no errors will occur if the code isn’t changed.” (`suggestion`) | [ESLint, Rule Structure](https://eslint.org/docs/latest/extend/custom-rules) |
| SARIF 2.1.0 | `level` | `"warning"`, `"error"`, `"note"`, `"none"` | “The rule specified by ruleId was evaluated and a serious problem was found.” (`error`); “a minor problem or an opportunity to improve the code was found” (`note`) | [SARIF §3.27.10](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| SARIF 2.1.0 | `kind` | `"pass"`, `"open"`, `"informational"`, `"notApplicable"`, `"review"`, `"fail"` (default) | “If level has any value other than "none" and kind is present, then kind SHALL have the value "fail".” | [§3.27.9](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| SARIF 2.1.0 | `rank` | 0.0 to 100.0; default -1.0 (unknown) | “representing the priority or importance of the result” | [§3.27.25](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| Semgrep | `severity` | `LOW`, `MEDIUM`, `HIGH`, `CRITICAL` | “The older levels ERROR, WARNING, and INFO match HIGH, MEDIUM, and LOW.” | [Semgrep rule syntax](https://docs.semgrep.dev/writing-rules/rule-syntax) |
| Semgrep schema | `severity` | The four above, plus `ERROR`, `WARNING`, `INFO`, `INVENTORY`, `EXPERIMENT` | The last two carry the comment “EXPERIMENTAL” | [rule_schema_v1.yaml](https://raw.githubusercontent.com/semgrep/semgrep-interfaces/main/rule_schema_v1.yaml) |
| rustc and Clippy | lint level | `allow`, `expect`, `warn`, `force-warn`, `deny`, `forbid` | “In rustc, lints are divided into six levels” | [rustc book, Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html) |
| rustc `deny` | | Error, but can be overridden | “A ‘deny’ lint produces an error if you violate it.” | [Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html) |
| rustc `forbid` | | Error, cannot be lowered | “unlike the ‘deny’ level, the ‘forbid’ level can not be overridden to be anything lower than an error” | [Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html) |
| Clippy groups | lint category | `correctness`, `suspicious`, `complexity`, `perf`, `style`, `pedantic`, `restriction`, `cargo`, `nursery`, `deprecated` | “the only lint group in Clippy whose lints are deny-by-default” (`correctness`); “Because style is subjective, this lint group is the most opinionated warn-by-default group in Clippy.” (`style`) | [Clippy's Lints](https://doc.rust-lang.org/clippy/lints.html) |
| XCCDF 1.2 | `@severity` | `unknown` (default), `info`, `low`, `medium`, `high` | “failing the rule does not imply failure to conform to the security guidance of the benchmark” (`info`) | [XCCDF §6.4.4.2, Table 9](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |

### Inferences
- **Disagreement on "must":** BCP 14 makes `MUST` and `SHALL` equal. The ISO Directives keep "must" for constraints that come from outside the document. A vocabulary has to name which one it follows.
- **Disagreement on "may not":** the 8th edition of the ISO Directives reads it as "it is not required that", not as a prohibition. It is unsafe wording for a ban.
- Severity (how bad a breach is), strength (how binding the rule is) and lock (who may change it) are three separate ideas. SARIF, Semgrep and ESLint record only the first. XCCDF keeps `@severity`, `@weight`, `@role` and `prohibitChanges` as four separate fields.
- "Never force-push" is an imperative, which ISO treats as a normal way to state a requirement. BCP 14 defines no strength for text without capitals. The strength would therefore have to live in a field, not be read from the sentence.

### Gaps
- **NOT VERIFIED:** the 9th edition (2021) text of the ISO/IEC Directives Part 2. A search result said it removed negative permissions from Table 5, but I could not open the page to check.

## 3. One statement per rule: EARS, ISO/IEC/IEEE 29148 and INCOSE

### Takeaway
INCOSE says one capability and one thought per statement, and says to avoid joining words such as "and", "or" and "unless". EARS gives a fixed sentence pattern but allows several responses in one requirement, so EARS alone does not guarantee one statement per rule. The ISO 29148 text could not be verified.

### Cited Findings

| Source | Rule | Quoted evidence | Location |
|---|---|---|---|
| INCOSE GtWR v4 | C5 Singular | “The need or requirement statement should state a single capability, characteristic, constraint, or quality factor.” | [Summary sheet, C5](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| INCOSE GtWR v4 | R18 Single Thought Sentence | “Write a single sentence that contains a single thought conditioned and qualified by relevant sub-clauses.” | [R18](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| INCOSE GtWR v4 | R19 Combinators | “Avoid words that join or combine clauses”; the list includes "and", "or", "then", "unless", "but" and "otherwise" | [R19](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| INCOSE GtWR v4 | R20 Purpose Phrases (keep the reason out of the statement) | “Avoid phrases that indicate the” "purpose of", "intent of" or "reason for" the statement | [R20](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| INCOSE GtWR v4 | Attributes held beside the statement | `A1 - Rationale`, `A3 - Trace to Source`, `A30 - Status of the Need or Requirement`, `A34 - Priority`, `A35 - Criticality or Essentiality`, `A40 - Type/Category`, `A41- Applicability` | [Attribute list](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) |
| EARS | Generic pattern | “While <optional pre-condition>, when <optional trigger>, the <system name> shall <system response>” | [EARS, Generic syntax](https://alistairmavin.com/ears/) |
| EARS | How many of each part | “Zero or many preconditions; Zero or one trigger; One system name; One or many system responses.” | [EARS ruleset](https://alistairmavin.com/ears/) |
| EARS | Always-active rules | “Ubiquitous requirements are always active (so there is no EARS keyword)” | [Ubiquitous](https://alistairmavin.com/ears/) |
| EARS | Keywords | `While` (state), `When` (event), `Where` (optional feature), `If`/`Then` (unwanted behaviour) | [EARS patterns](https://alistairmavin.com/ears/) |
| SBVR | Each rule stands alone | “An element of guidance means only exactly what it says, so it must say everything it means.” (Wholeness Principle) | [SBVR §16.3.3](https://www.omg.org/spec/SBVR/1.5/PDF) |
| SBVR | One rule failing does not void the rest | “If one element of guidance is invalidated or violated somehow, the rest still apply.” (Severability Principle) | [§16.3.1](https://www.omg.org/spec/SBVR/1.5/PDF) |
| ODRL | Atomic rule | “A Rule MUST have one action property value of type Action.” | [ODRL IM §2.6](https://www.w3.org/TR/odrl-model/) |
| ODRL | Splitting compound rules | “Where there are multiple Actions, then replace the existing Rule by newly created Rules (one for each of these Actions)” | [§2.7](https://www.w3.org/TR/odrl-model/) |
| SARIF | One-line text | “The shortDescription property SHOULD be a single sentence that is understandable when visible space is limited to a single line of text.” | [SARIF §3.49.9](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| XCCDF | A rule is the unit | “The basic unit of structure for a checklist is a rule.” | [XCCDF §5.2](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| ISO/IEC/IEEE 29148:2018 | Clause 5.2.5 exists | Table of contents entry: “Characteristics of individual requirements” | [Free sample, contents](https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf) |
| ISO/IEC/IEEE 29148:2018, **second-hand** | Singular | A research paper summarises it as “states exactly one capability, with no conjunctions” | [arXiv 2611.36969, Table I](https://arxiv.org/pdf/2611.36969) |

### Inferences
- **Disagreement:** EARS allows many system responses in one requirement. INCOSE R18 and R19 do not favour that.
- INCOSE lists "unless" as a word to avoid. By that test, "Never force-push unless the branch is yours" would be a rule plus an exception, held separately. SBVR also wants exceptions to be explicit, but accepts them in the rule's own wording or as a separate advice of permission.
- INCOSE keeps rationale, source, status, priority and applicability as attributes beside the statement. This is direct precedent for a one-sentence body with structured metadata.
- EARS always needs a "system name". A rule aimed at an AI assistant has an implied subject, so EARS fits only in part.

### Gaps
- **NOT VERIFIED:** the wording of "singular" in ISO/IEC/IEEE 29148:2018 clause 5.2.5 (paywalled). Do not quote it from the arXiv paper as if it were the standard.
- The full INCOSE guide, with explanations and examples for R18 and R19, was not read.

## 4. Locking, override and exemptions

### Takeaway
"Nearest wins, unless a farther layer locked it" has strong precedent: Windows Group Policy "Enforced" is almost exactly this, and CSS `!important`, rustc `forbid`, XCCDF `prohibitChanges` and Chrome mandatory policies are close relatives. Azure Policy, GitHub rulesets and Kubernetes take a different path: nothing overrides, everything applies, and the strictest result wins. Azure's policy exemption is the fullest waiver record found.

### Cited Findings

**Lock and override**

| System | Normal precedence | Lock or override | Quoted evidence | Source |
|---|---|---|---|---|
| Windows Group Policy | Nearest container wins | `Enforced`, a property of the GPO *link* | “The AD container closest to the computer or user overrides Group Policy set in a higher-level AD container.”; “you enforce a higher-level GPO’s policy settings by preventing GPOs in lower-level AD containers from overriding them” | [Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing) |
| Windows Group Policy | Two enforced links in one container | Highest link wins | “the highest GPO link set to enforced takes precedence” | [Enforced GPOs](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing) |
| Windows Group Policy | A lower container can opt out with Block Inheritance | Enforced beats the block | “Enforced is a link property and takes precedence over block policy inheritance, a container property.” | [Block Inheritance](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing) |
| Windows Group Policy | Processing order | Local, site, domain, organizational unit | “it overwrites policy that was applied earlier” | [Group Policy Hierarchy](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/policy/group-policy-hierarchy) |
| CSS origins | Author beats user beats browser | `!important` reverses the order | “a declaration can be marked important, which increases its weight in the cascade and inverts the order of precedence” | [CSS Cascade 5 §6.3](https://www.w3.org/TR/css-cascade-5/) |
| CSS cascade layers | Last layer wins | For important rules, first layer wins | “for normal rules the declaration whose cascade layer is last wins, and for important rules the declaration whose cascade layer is first wins” | [§6.1](https://www.w3.org/TR/css-cascade-5/) |
| rustc and Clippy | Inner attribute beats outer; attributes beat command-line flags | `forbid` | “setting one of them will prevent any later level for the same lint from taking effect” (`force-warn` and `forbid`) | [Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html) |
| rustc | Trying to change a forbidden lint | An error, not silence | “once a lint is set to “forbid”, it is an error to try to change its level except for deny, which is allowed inside a forbid context, but is ignored” | [Priority of lint level sources](https://doc.rust-lang.org/rustc/lints/levels.html) |
| rustc | `forbid` still has an escape | `--cap-lints` | “rustc --cap-lints warn will make lints set to ‘forbid’ just warn” | [Lint Levels, forbid](https://doc.rust-lang.org/rustc/lints/levels.html) |
| ESLint | Later configuration object wins | No per-rule lock found on the pages read | “the rule configuration is merged with the later object taking precedence over any previous objects” | [Configure Rules](https://eslint.org/docs/latest/use/configure/rules) |
| ESLint | `extends` inherits, then changes | | “uses extends to inherit all the traits of another configuration object or array (including rules, plugins, and language options) and can then modify all the options” | [Configuration Files](https://eslint.org/docs/latest/use/configure/configuration-files) |
| ESLint | Blanket switch for in-file comments | `noInlineConfig: true` | “When enabled, all inline configuration is ignored.” | [Configuration Files](https://eslint.org/docs/latest/use/configure/configuration-files) |
| Chrome policy | First source wins: platform, machine cloud, OS user, cloud user | Admin can reorder with `CloudPolicyOverridesPlatformPolicy` and similar | “the policy at top of the hierarchy is applied, and all other policies are ignored” | [Chrome policy management](https://support.google.com/chrome/a/answer/9037717?hl=en) |
| **Chrome policy: rule versus preference** | Two sets: `managed` and `recommended` | Mandatory beats recommended | “one set that is required and mandated by an administrator, and one set that is recommended for users but not required”; “a mandatory policy still overrides a recommended policy” | [Linux Quick Start](https://www.chromium.org/administrators/linux-quick-start/); [Chrome policy management](https://support.google.com/chrome/a/answer/9037717?hl=en) |
| **Chrome policy schema** | `can_be_mandatory` (default `true`), `can_be_recommended` (default `false`) | Set per policy | “recommended and allow the user to override it with UI, a command” line switch or an extension | [Chromium policy.yaml](https://chromium.googlesource.com/chromium/src/+/HEAD/components/policy/resources/new_policy_templates/policy.yaml) |
| XCCDF | Later selector wins | `prohibitChanges` on an item or a Profile | “An author SHOULD use this when they do not want to allow end users to change the item.” | [XCCDF §6.4.1, Table 5](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| Azure Policy | No override between scopes; all assignments count | Strictest result | “The net result of layering policy definitions is considered to be cumulative most restrictive.” | [Azure effect basics](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/effect-basics) |
| GitHub rulesets | No priority; rules are combined | Strictest version | “A ruleset does not have a priority.”; “the most restrictive version of the rule applies” | [About rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) |
| Kubernetes ValidatingAdmissionPolicy | Every matching policy is evaluated | All must pass | “For a request to be admitted it must pass all evaluations.” | [Validating Admission Policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/) |
| Open Policy Agent | The author decides | None built in | “Neither allow nor deny are keywords in Rego so if you want to treat them as contradictory, you control which one takes precedence explicitly.” | [OPA FAQ](https://www.openpolicyagent.org/docs/faq) |
| Open Policy Agent | Two different values for one complete rule | An error | “OPA returns an error in this case because the rule definitions are in conflict.” | [Policy Language](https://www.openpolicyagent.org/docs/policy-language) |
| Open Policy Agent | `labels` metadata | Nearest wins | “with inner-scope-wins precedence” | [Policy Language, Metadata](https://www.openpolicyagent.org/docs/policy-language) |

**Enforcement values**

| System | Field | Exact values | Quoted evidence | Source |
|---|---|---|---|---|
| Azure Policy | `effect` | `addToNetworkGroup`, `append`, `audit`, `auditAction`, `auditIfNotExists`, `deny`, `denyAction`, `deployIfNotExists`, `disabled`, `manual`, `modify`, `mutate` | “Each policy definition in Azure Policy has a single effect in its policyRule.” | [Effect basics](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/effect-basics) |
| Azure Policy | `enforcementMode` (assignment) | `Default`, `DoNotEnforce`, `Enroll` | “The policy effect isn't enforced during resource creation or update.” (`DoNotEnforce`) | [Assignment structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/assignment-structure) |
| Azure Policy | `overrides[].kind` (assignment) | `policyEffect`, `definitionVersion` | “allows you to change the effect of a policy definition without changing the underlying policy definition” | [Assignment structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/assignment-structure) |
| GitHub rulesets | `enforcement` | `disabled`, `active`, `evaluate` | “evaluate allows admins to test rules before enforcing them” | [REST: org rules](https://docs.github.com/en/rest/orgs/rules) |
| Kubernetes | `validationActions` (on the binding) | `Deny`, `Warn`, `Audit` | “Deny and Warn may not be used together” | [Validating Admission Policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/) |
| Kubernetes | `failurePolicy` (on the policy) | `Fail` (default), `Ignore` | “Allowed values are Ignore or Fail.” | [Validating Admission Policy](https://kubernetes.io/docs/reference/access-authn-authz/validating-admission-policy/) |
| OPA Gatekeeper | `enforcementAction` | `deny` (default), `dryrun`, `warn`; also `scoped` | “The supported enforcementActions are [deny, dryrun, warn] for constraints.” | [Gatekeeper violations](https://open-policy-agent.github.io/gatekeeper/website/docs/violations/); [enforcement points](https://open-policy-agent.github.io/gatekeeper/website/docs/enforcement-points/) |

**How an exemption or waiver is recorded**

| System | Reason | Expiry | Owner or approver | Other fields | Quoted evidence | Source |
|---|---|---|---|---|---|---|
| Azure exemption | `exemptionCategory`: `Waiver` or `Mitigated`; `displayName`, `description` | `expiresOn` (optional) | No required field; examples in free-form `metadata`: `requestedBy`, `approvedBy`, `approvedOn`, `ticketRef` | `policyAssignmentId`, `policyDefinitionReferenceId`, `resourceSelectors`, `assignmentScopeValidation` | “The exemption is granted because the policy intent is met through another method.” (Mitigated); “The exemption is granted because the non-compliance state of the resource is temporarily accepted.” (Waiver) | [Exemption structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/exemption-structure) |
| Azure, after expiry | | Kept as a record | | | “The object is preserved for record-keeping, but the exemption is no longer honored.” | [Exemption structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/exemption-structure) |
| Azure, who may grant | | | Needs rights on the *target assignment* | | “the creator of an exemption must have the exempt/Action verb on the target assignment” | [Azure scope](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/scope) |
| Azure, exclusion versus exemption | | | | `notScopes` is the permanent form | “Exemptions are recommended for time-bound or more specific scenarios” | [Azure scope](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/scope) |
| SARIF `suppression` | `justification` | None in §3.35 | None in §3.35 | `kind`: `inSource`, `external`; `status`: `accepted`, `underReview`, `rejected`; `location`; `guid` | “a user-supplied string that explains why the result was suppressed” | [SARIF §3.35](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| XCCDF `override` (on a result, not a rule) | `remark` (required) | None | `authority` (required) | `time`, `old-result`, `new-result` | “Name or other identification for the human principal authorizing the override” | [XCCDF §6.6.4.3, Table 27](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| GitHub ruleset bypass | None on the bypass entry | None on the bypass entry | `actor_type`: `Integration`, `OrganizationAdmin`, `RepositoryRole`, `Team`, `DeployKey`, `User` | `bypass_mode`: `always` (default), `pull_request`, `exempt` | “When bypass_mode is exempt, rules will not be run for that actor and a bypass audit entry will not be created.” | [REST: org rules](https://docs.github.com/en/rest/orgs/rules) |
| GitHub code scanning | `dismissed_reason`: `false positive`, `won't fix`, `used in tests`, `mitigated`; `dismissed_comment` | None seen | `dismissed_by` (in the response example) | `dismissed_at` | “Required when the state is dismissed.” | [REST: code scanning](https://docs.github.com/en/rest/code-scanning/code-scanning) |
| rustc | `reason` on any lint attribute | None, but `expect` warns when no longer needed | None | | “to give context why a certain attribute was added” | [Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html) |
| ESLint | Free text after `--` in a comment | None | None | Unused comments can be reported | “Configuration comments can include descriptions to explain why the comment is necessary.” | [Configure Rules](https://eslint.org/docs/latest/use/configure/rules) |

### Inferences
- There are **two opposing families**. *Precedence with a lock*: Group Policy, CSS, rustc, Chrome, XCCDF. *Combine, and the strictest wins*: Azure, GitHub, Kubernetes. The owner's choice belongs to the first family.
- When two layers both lock, CSS gives the win to the farther layer. For Group Policy, the page states the tie-break only for links in the same container. For links at different levels, it says a lower container cannot override an enforced domain policy.
- Group Policy puts the lock on the *link* between a rule set and a scope, not on the rule. rustc, CSS and XCCDF put it on the rule or item. Both have precedent.
- Lock and strength are separate. In CSS even a trivial style can be `!important`, and rustc `deny` and `forbid` give the same error but differ in lock.
- rustc raises an error when a nearer layer tries to change a locked rule. CSS and Group Policy apply the winner with no error described on the pages read.
- The most common waiver field is a reason. Among the systems read here, an expiry date appears only in Azure, and a named approver is a required field only in XCCDF.

### Gaps
- XCCDF's processing section (§7) lists `prohibitChanges` only as an inherited property. I found no step that says what a tool must do when a profile tries to change such an item.
- The old ESLint `eslintrc` cascade (nested folders, `root: true`) was not read. Only the current flat configuration was.
- GitHub's enterprise process for requesting a bypass was not verified; the page I tried returned 404.

## 5. Rule metadata and lifecycle

### Takeaway
Common fields are a stable identifier, a title or short text, a longer description, a rationale or help link, a severity and an applicability field. XCCDF and OSCAL have true status lists, and both include `deprecated`. ESLint has the best structured replacement record.

### Cited Findings

**Fields per rule**

| Source | Exact field names | Quoted evidence | Location |
|---|---|---|---|
| SARIF `reportingDescriptor` | `id` (required), `deprecatedIds`, `guid`, `deprecatedGuids`, `name`, `deprecatedNames`, `shortDescription`, `fullDescription`, `messageStrings`, `helpUri`, `help`, `defaultConfiguration`, `relationships` | “id SHALL contain a stable identifier for the rule and SHOULD be opaque” | [SARIF §3.49](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| SARIF: why opaque | | “Rule identifiers should be opaque – that is, they should not convey information to a user – because a rule's implementation might change over time.” | [§3.49.3](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| SARIF `reportingConfiguration` | `enabled` (default `true`), `level` (default `"warning"`), `rank`, `parameters` | “contains the information in a reportingDescriptor (§3.49) that a SARIF producer can modify at runtime” | [§3.50](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| SARIF `configurationOverride` | `descriptor`, `configuration` | “an auditor might want to confirm that a particular rule was reconfigured from a warning to an error” | [§3.51](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| Semgrep rule, required | `id`, `message`, `severity`, `languages`, and one pattern key | “Unique, descriptive identifier, for example: no-unused-variable” | [Rule syntax, Required](https://docs.semgrep.dev/writing-rules/rule-syntax) |
| Semgrep rule, optional | `options`, `fix`, `metadata`, `min-version`, `max-version`, `paths` (`include`, `exclude`) | “Arbitrary user-provided data; attach data to rules without affecting Semgrep behavior” (`metadata`) | [Rule syntax, Optional](https://docs.semgrep.dev/writing-rules/rule-syntax) |
| Semgrep Registry `metadata` | `category`: `best-practice`, `correctness`, `maintainability`, `performance`, `portability`, `security`; `technology`; `references` | “This helps to specify rulesets in Semgrep Registry.” (`technology`) | [Registry contribution](https://docs.semgrep.dev/contributing/contributing-to-semgrep-rules-repository) |
| Semgrep Registry, security rules | `confidence`, `likelihood`, `impact`: `HIGH`, `MEDIUM`, `LOW`; `subcategory`: `vuln`, `audit`, `secure default` | “Indicate confidence of the rule to detect true positives.” | [Registry contribution](https://docs.semgrep.dev/contributing/contributing-to-semgrep-rules-repository) |
| ESLint `meta` | `type`, `docs` (`description`, `dialects`, `frozen`, `recommended`, `url`), `messages`, `fixable`, `hasSuggestions`, `schema`, `defaultOptions`, `languages`, `deprecated` | “Specifies the languages the rule is designed to work with.” (`languages`) | [Rule Structure](https://eslint.org/docs/latest/extend/custom-rules); [Rule Deprecation](https://eslint.org/docs/latest/extend/rule-deprecation) |
| OPA annotations | `scope` (`rule`, `document`, `package`, `subpackages`), `labels`, `title`, `description`, `related_resources`, `authors`, `organizations`, `schemas`, `entrypoint`, `compile`, `custom` | No `severity` field; the documentation puts it under `labels` or `custom` in examples | [Policy Language, Annotations](https://www.openpolicyagent.org/docs/policy-language) |
| Azure definition `metadata` | `version`, `category`, `preview`, `deprecated`, `portalReview` | “Determines under which category in the Azure portal the policy definition is displayed.” (`category`) | [Definition structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/definition-structure-basics) |
| Chrome policy definition | `owners`, `caption`, `desc`, `supported_on`, `future_on`, `deprecated`, `device_only`, `features`, `tags` (risk tags) | “Each policy is tagged with risk tags that indicate potential privacy or” security risks | [Chromium policy.yaml](https://chromium.googlesource.com/chromium/src/+/HEAD/components/policy/resources/new_policy_templates/policy.yaml) |
| XCCDF item | `status`, `dc-status`, `version`, `title`, `description`, `warning`, `question`, `reference`, `metadata`, `abstract`, `cluster-id`, `extends`, `hidden`, `prohibitChanges` | “Interrogative text to present to the user during tailoring.” (`question`) | [XCCDF §6.4.1, Table 5](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| XCCDF Group and Rule | `rationale`, `platform`, `requires`, `conflicts`, `selected` (default true), `weight` (default 1.0) | “It denotes the importance of a group/rule.” (`weight`) | [§6.4.1, Table 6](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| XCCDF Rule | `id`, `severity`, `role` (`full`, `unscored`, `unchecked`), `ident`, `profile-note`, `fixtext`, `fix`, `check` or `complex-check`, `multiple`, `signature`; `impact-metric` (deprecated) | “A globally meaningful identifier for this rule.” (`ident`) | [§6.4.4.2, Table 9](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| XCCDF `platform` | CPE name or a reference to an applicability expression | “it SHALL apply to the same set of platforms as its nearest enclosing ancestor” (when it has no platform of its own) | [§6.2.5](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| OSCAL `control` | `id` (required), `class`, `title` (required), `param`, `prop`, `link`, `part`, nested `control` | Part names include `statement`, `guidance`, `example`, `overview`, `assessment-objective`, `assessment-method` | [OSCAL catalog metaschema 1.2.3](https://raw.githubusercontent.com/usnistgov/OSCAL/main/src/metaschema/oscal_catalog_metaschema.xml) |

**Status, deprecation and replacement**

| Source | Exact values or fields | Quoted evidence | Location |
|---|---|---|---|
| XCCDF `status` | `incomplete`, `draft`, `interim`, `accepted`, `deprecated` | “The intent of the <xccdf:status> element is to record the maturity or consensus level for its parent element.” | [§6.2.8](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| XCCDF status history | Many dated `status` entries; latest date wins | “element with the latest date SHALL be considered the latest status” | [§6.2.8](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf) |
| OSCAL control `status` (a `prop`; other values allowed) | `withdrawn`, `reserved`, `deprecated`, `conditional`, `superseded`, `modified`, `experimental` | “The control is no longer used. It may have been retired, incorporated into another control, or moved to a different control.” (`withdrawn`); “This control will be withdrawn.” (`deprecated`); “This control is a pilot or proposed control; not yet required.” (`experimental`) | [Catalog metaschema](https://raw.githubusercontent.com/usnistgov/OSCAL/main/src/metaschema/oscal_catalog_metaschema.xml) |
| OSCAL replacement links (`link/@rel`; other values allowed) | `reference`, `related`, `required`, `incorporated-into`, `moved-to` | “The containing control definition was moved to the” referenced control | [Catalog metaschema](https://raw.githubusercontent.com/usnistgov/OSCAL/main/src/metaschema/oscal_catalog_metaschema.xml) |
| ESLint `deprecated` (boolean or object) | `message`, `url`, `replacedBy[]` (`message`, `url`, `plugin`, `rule`), `deprecatedSince`, `availableUntil` | “This may be an empty array to explicitly state there is no replacement.” (`replacedBy`) | [Rule Deprecation](https://eslint.org/docs/latest/extend/rule-deprecation) |
| SARIF | `deprecatedIds`, `deprecatedNames`, `deprecatedGuids`; no status field in §3.49 | “each of which contains an id (see §3.49.3) by which this reporting item was known in some previous version of the analysis tool” | [§3.49.4](https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html) |
| Azure | `deprecated` and `preview` flags, `version` as Major.Minor.Patch | “the deprecation is captured as a boolean in the definition's metadata” | [Definition structure](https://learn.microsoft.com/en-us/azure/governance/policy/concepts/definition-structure-basics) |
| Clippy | A `DEPRECATED` list (name, reason) and a `RENAMED` list (old, new), each with `clippy::version` | “Deprecation “removes” lints by removing their functionality and marking them as deprecated” | [Clippy's Lints](https://doc.rust-lang.org/clippy/lints.html); [deprecated_lints.rs](https://raw.githubusercontent.com/rust-lang/rust-clippy/master/clippy_lints/src/deprecated_lints.rs) |
| ODRL (whole policy) | `dc:replaces`, `dc:isReplacedBy` | See section 1 | [§2.8](https://www.w3.org/TR/odrl-model/) |
| Semgrep | No rule-level deprecation field found on the syntax page, the registry page or in the schema | Absence, not a quote | [Schema](https://raw.githubusercontent.com/semgrep/semgrep-interfaces/main/rule_schema_v1.yaml) |

### Inferences
- **Disagreement on identifiers:** SARIF wants opaque, stable identifiers. Semgrep wants "descriptive" ones. SARIF handles both by pairing a stable `id` with a changeable `name`.
- **Disagreement on "deprecated":** in XCCDF it means “no longer needed”. In OSCAL it means the control *will be* withdrawn, and `withdrawn` is the end state.
- **Gap inside OSCAL:** the text for `superseded` mentions "superseded-by" links, but the listed `rel` values do not include that name. Other values are allowed, so this is an omission rather than an error.
- Applicability appears as `platform` (XCCDF), `languages` and `paths` (Semgrep), `languages` (ESLint), `supported_on` (Chrome) and `technology` (Semgrep Registry). This is direct precedent for filtering by language and technology.
- XCCDF `question` is precedent for asking the user yes/no questions while tailoring, which is close to the planned use of elicitation. For rules and groups, the text “SHOULD be a simple binary (yes/no) question” ([§6.4.1, Table 5](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf)).

### Gaps
- None of the per-rule field lists read here has a "risk tier" field. The nearest are Chrome's risk `tags`, Semgrep's `impact` and `likelihood`, and XCCDF's advice to select rules by a system's impact rating (§5.2).

## 6. How OSCAL profile resolution and XCCDF tailoring assemble a rule set

### Takeaway
Both start from a catalog or benchmark, apply a separate selection document, and output a new resolved document without changing the source. OSCAL settles duplicates by "first one found wins", or keeps both and warns. XCCDF settles them by "last selector wins". The OSCAL text read has no lock on a control. XCCDF has one (`prohibitChanges`), but does not say how tools must enforce it.

### Cited Findings

**OSCAL, step by step** (all from the [NIST profile resolution specification](https://pages.nist.gov/OSCAL/learn/concepts/processing/profile-resolution/), a draft, unless another link is given)

| Step | What happens | Quoted evidence |
|---|---|---|
| Phases | `import`, then `merge`, then `modify` | “It is strongly RECOMMENDED that implementations execute the following steps in the order that they are provided here (import, merge, modify).” |
| Output | A new catalog | “The process of consuming one or more OSCAL Profiles and the OSCAL Catalogs that they reference to produce a new tailored catalog.” |
| Import source | `href` to a catalog or another profile | “the tool MUST apply this specification to resolve it, then continue processing having imported the resulting catalog” |
| Import failure | Stop | “In the case that acquiring a resource fails, the tool MUST cease processing and provide an error.” |
| Circular import | Stop | “the processor MUST cease processing and generate an error” |
| Select | `include-all`, or `include-controls` with `with-ids` or `matching` (`pattern`, a glob) | “all controls in the referenced document whose id matches one of the listed pattern values (Glob matching) MUST be included” |
| Exclude | `exclude-controls`; always beats include | “Any control designated to be both included and excluded, MUST be excluded. This holds irrespective of the specificity of the selection for inclusion or exclusion.” |
| Scope of that rule | One import only | “Controls with duplicate IDs included under a different import are not discarded.” |
| Duplicates | `merge.combine.method` = `use-first` or `keep`; `merge` is deprecated | “the first control encountered MUST be kept, the rest MUST be discarded” (`use-first`) |
| What "first" means | Order in the import tree | “MUST be determined by a top-down, depth-first traversal of the source profile's import hierarchy” |
| Default for duplicates | `keep`, which can give an invalid result | “colliding controls will result in invalid results, as they will both appear in the results with the same ID” |
| Structure | One of `flat` (default), `as-is`, `custom` | “If more than one appears, processors MUST generate an error and cease processing.” |
| Change values | `modify` with `set-parameter` (`param-id`, `values`, `constraints`, and so on) | “If more than one set-parameter directive is given for the same parameter, all MUST BE applied, in the sequence given in the profile.” |
| Set-parameter detail | Some fields replace, others add | Replace: `class`, `depends-on`, `label`, `usage`, `values`, `select`. Add: `props`, `links`, `constraints`, `guidelines` |
| Unknown parameter | Warn and go on | “a warning SHOULD be issued. If no such parameter is found, processing MUST still continue.” |
| Change text | `modify` with `alter` (`control-id`), then `add` or `remove`; `position` = `before`, `after`, `starting`, `ending` | “A control can be altered by an alterobject inside "modify".” |
| Record of origin | `metadata`: `source-profile`, `resolution-tool`, `last-modified`, `version` | “SHOULD be set with a valid URI that points to the profile that resulted in this catalog” |
| Keep marker (references, not controls) | `prop` with name `keep` and value `always` | “MUST NOT be replaced by the addition of another resource, unless the new resource also has a child prop of name:keep and value:always” |

**OSCAL: the draft specification and the released metaschema (1.2.3) do not fully match**

| Topic | Draft specification | [Profile metaschema 1.2.3](https://raw.githubusercontent.com/usnistgov/OSCAL/main/src/metaschema/oscal_profile_metaschema.xml) |
|---|---|---|
| Parent controls | `with-parent-controls` described | Not present; only `with-child-controls` (`yes`, `no`) |
| ID remapping in an import | `mapping` child of `import` described | Not a child of `import` |
| `remove` criteria | `by-id`, `name-ref`, `ns-ref`, `class-ref`, `item-name` | `by-id`, `by-name`, `by-ns`, `by-class`, `by-item-name` |
| Source link | `source-profile` in metadata | `source-profile-uuid` as a property; `source-profile` as a link relation ([catalog metaschema](https://raw.githubusercontent.com/usnistgov/OSCAL/main/src/metaschema/oscal_catalog_metaschema.xml)) |

**XCCDF 1.2, step by step** (all from [NIST IR 7275 Rev. 4](https://csrc.nist.gov/files/pubs/ir/7275/r4/upd1/final/docs/nistir-7275r4_updated-march-2012_clean.pdf))

| Step | What happens | Quoted evidence | Section |
|---|---|---|---|
| Parts | `Benchmark` (rules), `Profile` (a named tailoring), `Tailoring` (profiles kept in a separate document) | “allows named tailorings (i.e., profiles) of a benchmark to be defined separately from the benchmark itself” | §6.7.1 |
| Three kinds of tailoring | Selectability, Value Modification, Property Modification | “A tailoring action selects or deselects a rule or group of rules.” | §5.2 |
| Selectors | `select`, `set-value`, `set-complex-value`, `refine-value`, `refine-rule` | “Table 22 defines the five kinds of selectors.” | §6.5.3 |
| What a profile may change on a rule | `selected`; and by `refine-rule`: the check selector, `weight`, `severity`, `role` | “Allows the author to select check statements and override the @weight, @severity, and @role of a Rule, Group, or cluster of Rules and Groups.” | §6.5.3 |
| Reason for a change | `remark` on `select`, `refine-value`, `refine-rule` | “containing explanatory material or other prose” | §6.5.3 |
| Loading order | Import, Noticing, Resolve, Items, Profiles, Tailoring, Abstract, Finalize | “loading MUST be complete before traversal begins” | §7.2.1, Table 32 |
| Inheritance | `extends`, on items and profiles; loops fail | “includes a loop, then indicate a processing error and Loading fails” | §7.2.2 |
| How inherited values combine | Five models: None, Prepend, Append, Replace, Override | “the property value is inherited; a property value explicitly defined on the extending object replaces an inherited value” (Replace) | §7.2.2, Table 33 |
| Which model for which field | None: `id`, `status`, `extends`, `abstract`, `signature`. Append: `requires`, `conflicts`, `fix`, all selectors. Replace: `selected`, `weight`, `severity`, `role`, `prohibitChanges`, `version`, `check`. Override: `title`, `description`, `rationale`, `platform` | “These properties cannot be inherited at all; they MUST be given explicitly” (None) | Table 33 |
| Conflicting selectors | Last one wins | “SHALL be processed in the order in which they appear in the XML”; “an extending <xccdf:Profile> MAY override the inherited selectors of the <xccdf:Profile> it extends” | §7.2.3.4 |
| Worked example | Later line beats earlier line | “Rule1 becomes "not selected", overriding the change to this setting from line 1” | §7.2.3.4 |
| Number of profiles | One per run | “At most one <xccdf:Profile> id MAY be specified in a single instance of document generation or assessment.” | §7.2.3.2 |
| Tailoring profile replaces a benchmark profile | "Shadowing", when `id` and `extends` both equal the original `id` | “the shadowed benchmark profile effectively becomes invisible” | §6.7.3 |
| Same `id` without `extends` | An error | “An error is thrown during processing” | §6.7.3, Table 30 |
| Dependencies | `requires`, `conflicts`; can only turn a rule off | “SHALL NOT change from deselected to selected based on their” `requires` and `conflicts` elements | §7.2.3.3.2 |
| Checked once, in order | Later changes do not reopen it | “prior evaluations SHALL NOT change, even if their results become "incorrect" after subsequent items are processed” | §7.2.3.3.2 |
| Wrong platform | Result is `notapplicable`; a deselected rule is `notselected` | “the current platform (if known by the product) is not a member of the set of platforms for this item” | §7.2.3.3.1, Table 35 |
| Manual changes | Saved as a new `Tailoring` | “the product SHOULD generate a new <xccdf:Tailoring> element to record these actions” | §7.2.3.2, Table 34 |

**Side by side**

| Question | OSCAL | XCCDF |
|---|---|---|
| Same rule, two sources | First in depth-first order wins (`use-first`), or both stay (`keep`) | Last selector wins; the source rule is not duplicated |
| Include and exclude both match | Exclude always wins, within one import | The later `select` wins |
| Lock | None found for controls | `prohibitChanges` |
| Reason for a change | None found in the resolution specification; `remarks` fields exist in the metaschema | `remark` on `select`, `refine-value` and `refine-rule` |
| Rule not applicable to the target | Left to the profile author | `platform` is checked at run time |
| Many layers | Profiles import profiles, to any depth | `extends` chain, but a profile in a tailoring document cannot itself be extended |

### Inferences
- **Direct disagreement:** OSCAL is first-wins, XCCDF is last-wins, and OSCAL's exclude-beats-include has no match in XCCDF. A nearest-wins design must state its order explicitly.
- With OSCAL `use-first`, listing the project layer first and the organization layer last gives nearest-wins. Nothing in the text read would then let the organization layer lock a rule.
- XCCDF Table 33 is the strongest model for *how* to merge field by field. It never inherits `id` or `status`, replaces scalar values, and appends relationships.
- XCCDF lists `prohibitChanges` under the "Replace" model. Read literally, an extending item could replace `true` with `false`, which would remove the lock. The text does not discuss this.
- Both systems keep the recorded choices apart from the source rules and record where the result came from. That fits read-only layers with a separate project configuration file.

### Gaps
- NIST's catalog and profile tutorials, and the behaviour of real OSCAL or XCCDF tools, were not checked. The findings are what the specifications say, not what tools do.
- The OSCAL profile resolution page has no section numbers, so its rows cite the page only.
