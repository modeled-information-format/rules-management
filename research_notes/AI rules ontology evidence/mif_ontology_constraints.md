# What a new MIF ontology `ai-rules` must and may contain

Reading guide:

- Paths are relative to `/Volumes/zircote/Projects/modeled-information-format/repos/`.
- A citation is `path:line` and then an exact quote. `MIF@origin/main:FILE:LINE` means the file at that git ref, read with `git show`.
- Without a ref, the citation is the checked-out working tree: MIF at `2d9d07a` (= tag v1.7.0), ontologies at `2ec8f81`, mif-rs at `5088c997`.
- "EXPERIMENT" marks a result that I got by running the installed `mif-cli 0.22.0` on scratch files in `/private/tmp/claude-501/s/721460841059/scratchpad/t`. No repository was changed.
- Facts stand under "Cited Findings". My own reasoning stands only under "Inferences".

**Warning on stale checkouts.** Two of the three local checkouts are behind their remote, and the difference changes an answer. MIF `main` is 8 commits behind `origin/main`, and ontologies `main` is 4 behind (`git status -sb`). The missing commits reverse the namespace underscore rule. See "Naming rules".

## Which existing entity types model a rule, policy, constraint, standard, preference, control, guideline or practice?

### Takeaway
No type in the 30 corpus ontologies is defined for an instruction to an AI assistant, and none is named rule, preference, guideline or principle in a general sense. `constraint` in enterprise-architecture is the nearest in shape (statement, hardness with "Soft: a preference", scope, authority), but its description binds designs for business capabilities. `policy` in engineering-base is the nearest in name, but it has no field for the statement.

### Cited Findings

**There is no `principle` type.** A search for "principle" in all `ontologies/ontologies/*.yaml` finds only prose, such as a comment on FAIR principles and one fitness description. enterprise-architecture has 14 types: business-capability, value-stream, value-stage, constraint, standard, stakeholder, goal, course-of-action, resource, role, organization-unit, business-process, information-concept, data-object. The assignment's premise that `principle` exists there is not correct.

**`constraint`** (enterprise-architecture 0.4.1), base semantic
- `ontologies/ontologies/enterprise-architecture.ontology.yaml:260` "A condition every design for the capabilities in scope must satisfy, stated in EARS form, with type, hardness, authority, and scope"
- Traits: lifecycle, owned, reviewed. `ontologies/ontologies/enterprise-architecture.ontology.yaml:263` "- lifecycle"
- Required: name, statements, constraint_type, hardness (lines 267-271). `ontologies/ontologies/enterprise-architecture.ontology.yaml:271` "- hardness"
- `statements` is an array with `minItems: 1`. `ontologies/ontologies/enterprise-architecture.ontology.yaml:281` "The constraint as EARS sentences using shall, usually one"
- `constraint_type` enum (lines 297-308): regulatory, contractual, financial, temporal, organizational, technical-platform, architectural, data, security, accessibility, interoperability. `ontologies/ontologies/enterprise-architecture.ontology.yaml:309` "What kind of authority the constraint rests on"
- `hardness` enum (lines 312-315): hard, firm, soft. `ontologies/ontologies/enterprise-architecture.ontology.yaml:316` "Hard: no exception, the design changes. Firm: departure only through a dated, approved exception. Soft: a preference; departure needs a rationale"
- `status` enum (lines 319-323): proposed, active, superseded, retired. It narrows the field of the trait `lifecycle`.
- `modalities` item enum (lines 347-350): obligation, prohibition, permission.
- `rule_kind` enum (lines 354-356): behavioral, definitional. `ontologies/ontologies/enterprise-architecture.ontology.yaml:357` "Behavioral: can be violated, so it carries a hardness. Definitional: true by definition, and belongs in the ontology rather than the register"
- `ears_patterns` item enum (lines 287-293): ubiquitous, event-driven, state-driven, unwanted-behavior, optional-feature, complex.
- Other fields: `scope` (`ontologies/ontologies/enterprise-architecture.ontology.yaml:330` "Identifiers of the capabilities the constraint binds"), `authority`, `exception_path`, `verification`, `changed_by`, `consequence`, `valid_from`, `valid_until`, `review_period`, `review_triggers`, `scope_dimensions`, `acceptance_criteria` (lines 325-412).
- It has no `negative_examples`.
- Fit by its own text: partly. The shape fits one statement. The subject is "every design for the capabilities in scope", and `scope` holds capability ids.
- Its ontology says why it is not an `obligation`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:11` "constraint is not a subtype of `obligation`: architectural, temporal, and"

**`standard`** (enterprise-architecture), base semantic, trait versioned, required: name, no enums
- `ontologies/ontologies/enterprise-architecture.ontology.yaml:415` "An external standard or specification issued by a standards or industry body"
- Fit by its own text: no. It is an external document, not one statement. It could be a source that a rule comes from.

**`policy`** (engineering-base 0.4.0), base semantic, trait cited, required: policy_name, no enums
- `ontologies/ontologies/engineering-base.ontology.yaml:271` "A policy: a rule governing access, retention, classification, or change, enforced across the lifecycle"
- Fields: `policy_name`, `scope` ("What the policy governs"), `enforcement` (`ontologies/ontologies/engineering-base.ontology.yaml:292` "Mechanism that enforces it (policy-as-code, gate, ABAC tag)"). No field holds the statement of the rule.
- Its negative examples exclude disciplines, corrective controls, practices and standards clauses. For example `ontologies/ontologies/engineering-base.ontology.yaml:275` "Error budget policy is an engineering practice where teams track the difference between their SLO and actual uptime"
- The trait `cited` requires the MIF field `citations`, so every policy document must have citations.
- Fit by its own text: partly. It is "a rule", but limited to access, retention, classification or change.

**`engineering-practice`** (engineering-base), base semantic, trait cited, required: practice_name, no enums
- `ontologies/ontologies/engineering-base.ontology.yaml:163` "An organizational, cultural, or operating practice (e.g. blameless postmortems, you-build-it-you-run-it, data mesh, federated governance)"
- Fields: practice_name, description, evidence, origin (lines 176-186).
- Fit by its own text: poor. It names a practice of an organization, not one instruction.

**`process-discipline`** (engineering-base), base semantic, trait cited, required: discipline_name, no enums
- `ontologies/ontologies/engineering-base.ontology.yaml:188` "A governance or production-readiness discipline (e.g. PRR, ORR, change enablement, acceptance criteria, stewardship cadence)"
- Fields: discipline_name, purpose, criteria, stage (lines 196-206).
- Fit by its own text: poor.

**`control`** (engineering-base), base semantic, trait cited, required: control_name, no enums
- `ontologies/ontologies/engineering-base.ontology.yaml:215` "A control or safeguard governing a component, artifact, or asset (security, data-governance, or compliance control)"
- It has a statement field: `ontologies/ontologies/engineering-base.ontology.yaml:240` "What the control requires"
- Its negative examples exclude policies: `ontologies/ontologies/engineering-base.ontology.yaml:218` "A policy restricts production container builds to a centrally-approved base-image set, requiring a review process for exceptions."
- Fit by its own text: poor for a coding or style rule. It governs a component, artifact or asset.

**`architectural-decision`** and **`design-pattern`** (engineering-base), base semantic
- Decision: traits dated and cited, required decision and rationale, status enum proposed/accepted/deprecated/superseded (lines 75-107). `ontologies/ontologies/engineering-base.ontology.yaml:76` "An architectural decision with full context"
- Pattern: trait cited, required pattern_name, context, solution (lines 108-135). `ontologies/ontologies/engineering-base.ontology.yaml:109` "A design pattern or architectural pattern"
- Fit by their own text: no. A decision could be the source of a rule.

**`security-policy`** (software-security 0.5.0), base **procedural**, traits versioned, documented, cited, required: policy_name, no enums
- `ontologies/ontologies/software-security.ontology.yaml:669` "A security policy grounded in an OSCAL system security plan / profile"
- `ontologies/ontologies/software-security.ontology.yaml:674` "base: procedural"
- Fit by its own text: no. It is a system security plan.

**`security-control`** (software-security), base semantic, subtype of `control`, traits cited, versioned, required: control_id, control_name
- `ontologies/ontologies/software-security.ontology.yaml:297` "A security control or safeguard (the security specialization of the generic engineering-base `control`)"
- `baseline` enum (lines 327-331): low, moderate, high, privacy.
- One negative example is very close to an AI coding rule, and says that it is **not** this type: `ontologies/ontologies/software-security.ontology.yaml:299` "A prescriptive safeguard requires that code changes be reviewed and approved by a second person before merging"
- Fit by its own text: no.

**`security-framework`** (software-security), base semantic, required framework_name, scope. `ontologies/ontologies/software-security.ontology.yaml:868` "A security or assurance framework, taxonomy, or standard". Fit: no, but it could be a source.

**`attack-mitigation`** (software-security), base **procedural**, trait cited, required mitigation_id, name. `ontologies/ontologies/software-security.ontology.yaml:116` "A course of action that mitigates one or more ATT&CK techniques". Fit: no.

**data-engineering 0.6.0**, all base semantic, trait cited, no enums
- `data-governance-policy`, required policy_name: `ontologies/ontologies/data-engineering.ontology.yaml:115` "A governance policy or control: a rule governing access, retention, classification, or stewardship of data". Fit: no, only data.
- `data-quality-rule`, required rule_name: `ontologies/ontologies/data-engineering.ontology.yaml:151` "A data quality rule, check, or assertion applied to data to detect or prevent defects". It is the only type with "rule" in its name. Fit: no, only data.
- `data-contract`, required name: `ontologies/ontologies/data-engineering.ontology.yaml:47` "A data contract: an enforceable agreement on schema". Fit: no.

**regulatory-legal 0.4.0**, base semantic
- `obligation`, trait cited, required obligation_statement and obligation_type, enum duty/prohibition/permission/power/right: `ontologies/ontologies/regulatory-legal.ontology.yaml:153` "A legal obligation, norm, or deontic qualification". It has a single statement field and a modality. Fit: no, it is legal.
- `compliance-regulation`, traits cited, dated, versioned, required regulation_name and jurisdiction, enum statute/regulation/directive/customary-law/case-law (line 636 on). Fit: no.
- `control-mapping`, required obligation_ref, control_ref, mapping_relation, enum equivalent-to/subset-of/superset-of/intersects-with/no-relationship (line 433 on). Fit: no.

**Other domains**
- `golden-path` (platform-engineering), trait cited, required path_name: `ontologies/ontologies/platform-engineering.ontology.yaml:167` "A paved-road workflow: the opinionated, supported way to build, ship, or operate a class of software, with guardrails". Fit: no, a workflow with stages.
- `husbandry-practice` and `agronomic-practice` (regenerative-agriculture-research) are subtypes of `engineering-practice`; `grant-program` and `compliance-regulation` there are subtypes of `policy`. `ontologies/ontologies/regenerative-agriculture-research.ontology.yaml:825` "- policy"
- `emf-exposure-limit` (non-ionizing-radiation): `ontologies/ontologies/non-ionizing-radiation.ontology.yaml:147` "A named regulatory or guideline exposure limit/reference level". Fit: no.
- `proposition` (research) has one required field `statement`, but `ontologies/ontologies/research.ontology.yaml:107` "A falsifiable proposition or hypothesis under test". Fit: no.

**Outside the corpus: the AI Memory profile** (`MIF/profiles/ai-memory/ontology.yaml`, id `ai-memory`, 1.0.0)
- `observation`, base semantic, one required field `statement`: `MIF/profiles/ai-memory/ontology.yaml:104` "A semantic memory of a discrete fact the agent learned"
- `skill`, base procedural, required name and steps: `MIF/profiles/ai-memory/ontology.yaml:125` "A procedural memory of a replayable how-to sequence"
- Fit by their own text: no. One is a fact and the other a sequence of steps.

**No preference type.** The word appears as a namespace (`ontologies/ontologies/mif-base.ontology.yaml:40` "preferences:") and in the hardness text above, but no entity type has it as its name.

### Inferences
- The corpus supports the owner's choice of a new ontology: every candidate is either tied to another subject or lacks a statement field.
- `constraint` gives the best precedent for field shapes: a closed list for strength, separate `scope`, `authority`, `exception_path`, and a modality.
- The discovery patterns of enterprise-architecture suggest `constraint` for any sentence of the form "When ... shall" (line 812). If `ai-rules` extends enterprise-architecture, an EARS-shaped rule would match that pattern.

### Gaps
- I judged fit only from descriptions, fields and negative examples. I did not run the embedding classifier.
- I read in full the types whose names match rule, policy, constraint, standard, preference, control, guideline, practice, principle, obligation, regulation, discipline, protocol, limit or similar. I read the other types by name only.

## Which existing types could be the target of a category?

### Takeaway
`technology` in mif-generic is the general target for a technology. No type exists for a programming language, a purpose, a project or a risk tier in the engineering chain.

### Cited Findings
- `technology` (mif-generic 1.1.0), base semantic, only `name` (required): `ontologies/ontologies/mif-generic.ontology.yaml:39` "A tool, system, framework, standard, or product."
- `component` (engineering-base), required name and responsibility: `ontologies/ontologies/engineering-base.ontology.yaml:43` "A software/system component, module, or service"
- `artifact` (engineering-base), required name: `ontologies/ontologies/engineering-base.ontology.yaml:242` "A produced, content-addressable artifact (software package/build, dataset, model, report)"
- `data-platform` (data-engineering): `ontologies/ontologies/data-engineering.ontology.yaml:260` "A named data platform, tool, catalog, or engine (e.g. Snowflake, Postgres, dbt, Airflow, Kafka, Iceberg, Unity Catalog)"
- `security-tool` (software-security): `ontologies/ontologies/software-security.ontology.yaml:522` "A legitimate tool that can be used by adversaries or defenders"
- `business-capability` (enterprise-architecture): `ontologies/ontologies/enterprise-architecture.ontology.yaml:64` "What the business does, independent of how, who, or with which system; owned by business architecture and decomposed by level"
- `concept` (mif-generic): `ontologies/ontologies/mif-generic.ontology.yaml:16` "An abstract idea, theme, method, or topic."
- `developer-portal` and `portal-plugin` (platform-engineering) are subtypes of `component`. `observability-resource` is a subtype of `technology`.
- Languages: no entity type has "language" in its name as a programming language. One field exists, `ontologies/ontologies/software-security.ontology.yaml:191` "implementation_languages:", on `malware`.
- Risk: `ontologies/ontologies/biology-research-lab.ontology.yaml:942` "risk_level:" is a field of a lab protocol, and `ontologies/ontologies/software-security.ontology.yaml:603` "- name: supply-chain-risk" is a risk record. Neither is a risk tier of a project.
- A `project` type exists only in biology-research-lab.
- MIF composes domain categories from `type`, `namespace` and `entity.entity_type`, and warns against a flat field at the top level: `MIF/SPECIFICATION.md:499` "fields defined above; MIF therefore does **not** define a separate flat". `MIF/SPECIFICATION.md:550` "domain categories through `type`, `namespace`, and `entity.entity_type` rather than"
- Every document may also carry `tags`, `entities` references and scalar `properties`: `MIF/SPECIFICATION.md:564` "so cannot be relationships. Each value MUST be a string, a number, a boolean, or"
- The core type `uses` has the meaning `MIF/SPECIFICATION.md:1590` "Utilizes a technology/tool"

### Inferences
- The MIF warning is about a flat `category` field that repeats the base types. Attributes in the `entity` block that an entity type declares, such as a list of languages, are the normal mechanism of section 7.6, so I do not read the warning as a ban on them.
- MIF supports two forms for a category: an attribute with a closed or open list, or a relationship to an entity such as a `technology`. Neither is prescribed.
- A relationship target of type `technology` needs mif-generic in the chain. mif-base and shared-traits alone do not give it.

### Gaps
- NOT VERIFIED: whether any repository outside these three has a list of languages or risk tiers.

## Which traits fit, and what are their fields?

### Takeaway
All the named traits exist. lifecycle, renewable, owned, reviewed, tagged, scored, versioned, cited and categorized are in shared-traits; provenance is in mif-base. They combine without a conflict, but `cited` forces every document to have citations.

### Cited Findings

| Trait | Fields (exact names and types) | Where |
| --- | --- | --- |
| `lifecycle` | `status` string without an enum; `status_history` array of {from_status, to_status, changed_at, changed_by, reason} | shared-traits 28-50 |
| `renewable` | `effective_date` date, `expiration_date` date, `renewal_date` date, `auto_renew` boolean | shared-traits 51-68 |
| `owned` | `owner` object {name, role, contact, department}; `steward` object {name, role} | shared-traits 205-226 |
| `reviewed` | `review_status` enum [draft, pending_review, in_review, approved, rejected, revision_required]; `reviewer` string; `review_date` date; `review_notes` string; `approval_chain` array of {role, approver, status, date} | shared-traits 450-482 |
| `categorized` | `category` string, `subcategory` string, `taxonomy` array of strings | shared-traits 376-389 |
| `tagged` | `tags` array of strings, `labels` object | shared-traits 390-399 |
| `scored` | `scores` array of {category, score, max_score, scored_at, scorer} | shared-traits 354-372 |
| `versioned` | `version` string with pattern `^\d+\.\d+\.\d+.*$`; `changelog` array of objects | shared-traits 533-542 |
| `cited` | no fields; `requires: [citations]` | shared-traits 520-523 |
| `dated` | `decision_date` date, `review_date` date | shared-traits 524-532 |
| `attributed` | `attributed_to` array of strings | shared-traits 580-586 |
| `auditable` | `audit_log`, `last_audit_date`, `next_audit_date`, `audit_status` enum | shared-traits 72-103 |
| `provenance` | `source` string, `author` string | mif-base 99-107 |
| `confidence` | `confidence` number | mif-base 92-97 |
| `timestamped` | `created_at`, `updated_at`, both date-time | mif-base 80-90 |

- Trait descriptions: `ontologies/ontologies/shared-traits.ontology.yaml:29` "Adds lifecycle state tracking with transitions"; `ontologies/ontologies/shared-traits.ontology.yaml:52` "Adds renewal/expiration tracking for time-limited entities"; `ontologies/ontologies/shared-traits.ontology.yaml:206` "Adds ownership and responsibility tracking"; `ontologies/ontologies/shared-traits.ontology.yaml:451` "Adds review/approval workflow"; `ontologies/ontologies/shared-traits.ontology.yaml:391` "Adds flexible tagging"; `ontologies/ontologies/shared-traits.ontology.yaml:355` "Adds scoring/rating data"; `ontologies/ontologies/shared-traits.ontology.yaml:521` "Requires citations/sources"; `ontologies/ontologies/mif-base.ontology.yaml:100` "Adds source tracking"
- A trait's `requires` is binding: `MIF/SPECIFICATION.md:2163` "has the trait MUST have them. An empty list is a value, and `null` is not."
- An entity type may narrow a trait field: `MIF/SPECIFICATION.md:2154` "Entity definition wins". `constraint` does so with `status`.
- Two traits that define one field differently are an error: `MIF/SPECIFICATION.md:2151` "Error at composition time". One name to watch is `review_date`, which both `reviewed` and `dated` define; both definitions are `type: string, format: date`.
- Several concerns are also MIF core fields outside the entity block: `tags`, `temporal.validFrom` and `validUntil`, `provenance`, `citations`, `created`, `modified`. The AI Memory profile notes this for its own traits: `MIF/profiles/ai-memory/ontology.yaml:159` "The values themselves are stored in the core fields: temporal, provenance, and"
- EXPERIMENT: one entity type with lifecycle, renewable, owned, reviewed, tagged, scored, versioned, provenance and categorized, in an ontology that extends engineering-base, gave no `trait-conflict`.

### Inferences
- `lifecycle.status` has no closed list, so an ontology that wants fixed states must redefine `status` in the entity type.
- `tagged.tags` and `renewable` dates partly repeat the core fields `tags` and `temporal`. Using both creates two places for one fact.
- `cited` fits imported or standards-based rules, but it would make a simple personal preference without a source invalid.
- No trait has a field for a lock, a strength, or a layer. Those would be new.

### Gaps
- I did not find a statement in MIF about whether to prefer the core field or the trait field when both exist, apart from the AI Memory note.

## Which relationships exist, and which are missing?

### Takeaway
`supersedes`, `conflicts-with` and `derived-from` exist for any type. `overrides`, `applies-to` and `exempts` exist in no corpus ontology and are not MIF core types.

### Cited Findings

| Need | Exists? | Evidence |
| --- | --- | --- |
| supersedes | Yes, core type and mif-base, any ends | `ontologies/ontologies/mif-base.ontology.yaml:123` "Newer record replaces older one" |
| conflicts-with | Yes, core type and mif-base, symmetric, any ends | `ontologies/ontologies/mif-base.ontology.yaml:135` "Record contradicts another" |
| derived-from | Yes, core type and mif-base, any ends | `ontologies/ontologies/mif-base.ontology.yaml:129` "Record was derived from another" |
| relates-to | Yes, core type and mif-base, symmetric, any ends | `ontologies/ontologies/mif-base.ontology.yaml:117` "General association between records" |
| overrides | **Missing** | No key `overrides:` in any `ontologies/*.yaml`, also at `origin/main` |
| applies-to | **Missing** | Only narrow relatives, below |
| exempts | **Missing** | No key `exempts:`. "exempt" is only an enum value, as at `ontologies/ontologies/shared-traits.ontology.yaml:148` "- exempt" |

- The nine core types are RelatesTo, DerivedFrom, Supersedes, ConflictsWith, PartOf, Implements, Uses, Created, MentionedIn (`MIF/SPECIFICATION.md:1580` "For maximum interoperability, implementations SHOULD recognize these nine core types:", table at 1582-1592). `part-of`, `uses`, `created` and `mentioned-in` need no ontology definition.
- Near relatives, each limited to its own types:
  - `refines`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:774` "A constraint narrows a broader constraint for part of its scope"
  - `conflicts-with-constraint`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:767` "the pair needs a precedence decision"
  - `constrains`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:603` "A constraint binds a capability, value stream, stage, or component; every design for the target must satisfy it"
  - `imposed-by`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:656` "A constraint comes from a legal act, regulation, obligation, contract, authority, standard, policy, or architectural decision"
  - `implemented-by` (enterprise-architecture 669), from constraint to policy, control or architectural-decision
  - `governs`: `ontologies/ontologies/engineering-base.ontology.yaml:381` "A control or policy governs a component or artifact"
  - `applies-in` (regulatory-legal 679), from legal-act to jurisdiction
  - `applies` (scientific 759), from research-investigation to protocol-application
  - `enforces` (data-engineering 309), from data policy or contract to data-quality-rule
- A relationship limited by `from` cannot be used by a new type. EXPERIMENT: in an ontology that extends engineering-base, `implements` from a new type gave `forbidden-source` and `forbidden-target` errors, because engineering-base limits it: `ontologies/ontologies/engineering-base.ontology.yaml:372` "- component". `supersedes` was accepted without any definition. The undeclared `exempts` gave `undeclared-relationship`, an error.
- A relationship may declare typed `metadata` keys: `MIF/SPECIFICATION.md:2404` "The keys that `metadata` can have in a concept, each with its type". None of them can be required: `MIF/SPECIFICATION.md:2429` "Its JSON-LD holds the same `metadata`, and RDF holds it as one JSON value. No key is"
- MIF 1.8.0 adds `phrases` to a relationship; MIF 1.9.0 adds `inverse` and `weight`. `MIF@v1.9.0:CHANGELOG.md:37` "- **An ontology can name the inverse of a relationship and give it a weight**, with the new"

### Inferences
- "Nearest wins, with locks" can be computed from the layer of a document and a lock attribute. MIF has no concept of a lock on a document or of a rule layer. An `overrides` relationship would be an explicit statement on top, not something that MIF needs.
- `supersedes` means that a record is replaced everywhere. It is not a good fit for "wins in this project only".

### Gaps
- NOT VERIFIED: how `mif-retrieval` treats `inverse` and `weight` from an ontology.

## Naming rules

### Takeaway
Ids and entity type names must match `^[a-z][a-z0-9-]*$`; relationship names are lowercase with hyphens. **ADR-001 (underscore prefix) has been superseded upstream by ADR-006 since 2026-12-31: write `semantic/...`, not `_semantic/...`.** Both spellings are read as equal, also by mif-rs 0.22.0.

### Cited Findings

**Ids and names**
- Ontology id: `MIF/schema/ontology/ontology.schema.json:16` "^[a-z][a-z0-9-]*$". `ai-rules` matches.
- Entity type name: `MIF/schema/ontology/ontology.schema.json:150` "^[a-z][a-z0-9-]*$". EXPERIMENT: mif-cli refuses a file with the type name `Bad_Name`.
- `base` is one of three words: `MIF/schema/ontology/ontology.schema.json:159` "enum": ["semantic", "episodic", "procedural"]. `name` and `base` are both required: `MIF/schema/ontology/ontology.schema.json:145` "required": ["name", "base"].
- `version` is required, and only its first three numbers are checked: `MIF/schema/ontology/ontology.schema.json:21` "pattern": "^\\d+\\.\\d+\\.\\d+.*$"
- File name in the corpus: `ontologies/scripts/validate-ontologies.py:558` "needs the file name {oid}.ontology.yaml"

**Relationship names**
- `MIF/SPECIFICATION.md:2453` "A concept uses the name as its relationship `type` (§8.1.1), so a name SHOULD be in"
- A document cannot use a name with an underscore: `MIF/SPECIFICATION.md:1568` "its meaning. A name with an underscore does not match the token pattern above, so a concept"
- The ontology schema does not check it. The corpus validator does: `ontologies/scripts/validate-ontologies.py:278` "no document can use this name; write it in lowercase with hyphens". EXPERIMENT: mif-cli 0.22.0 loaded an ontology with `bad_name` and said nothing.

**Names of an ancestor**
- MIF allows a second definition, which replaces the first: `MIF/SPECIFICATION.md:2262` "The one read later, as a whole"
- The corpus does not want that: `ontologies/docs/reference/ontology-corpus.mdx:244` "In this corpus, use a name no ancestor uses: see below."
- The reason is global ids: `ontologies/docs/how-to/add-a-domain-ontology.md:112` "# no ancestor uses: the JSON-LD projection ids are global (mif:entityType/<name>)."
- For relationships: `ontologies/ontologies/mif-base.ontology.yaml:113` "# this one does not redeclare these names; it narrows an endpoint by declaring a"
- For traits: `ontologies/docs/reference/ontology-corpus.mdx:245` "To add a field, declare a trait with a new name that `extends` the inherited one."
- Entity attributes SHOULD NOT be called `id` or `type`: `MIF/SPECIFICATION.md:1460` "concept cannot be converted to RDF. An ontology SHOULD NOT use these two names."

**Namespaces: what ADR-001 decides, and what replaced it**
- ADR-001 as checked out locally: `ontologies/docs/adr/ADR-001-underscore-prefixed-base-namespaces.md:150` "Adopt **Option 2**. The three base-type namespaces are underscore-prefixed". Domain ontologies add their own namespaces without an underscore.
- At `origin/main` its status is superseded: `ontologies@origin/main:docs/adr/ADR-001-underscore-prefixed-base-namespaces.md:38` "superseded by"
- ADR-006: `ontologies@origin/main:docs/adr/ADR-006-base-type-namespaces-without-underscore.md:153` "1. **The form to write has no underscore.** `mif-base` declares `semantic`,". `ontologies@origin/main:docs/adr/ADR-006-base-type-namespaces-without-underscore.md:157` "2. **The older form is only read.** `_semantic/x` means `semantic/x`. No check in"
- `_public`, `_shared`, `_local` and `_system` keep their underscore: `ontologies@origin/main:docs/adr/ADR-006-base-type-namespaces-without-underscore.md:161` "3. **The visibility prefixes keep their underscore** (owner, 2026-12-31)."
- The same change in the specification (MIF ADR-038): `MIF@origin/main:SPECIFICATION.md:1962` "**The older form.** Until version 1.9.0, the form to write had an underscore:"
- Both changes are merged but **unreleased**: `git tag --contains` gives no tag for MIF `8f41911` or ontologies `69e1e3a`. The latest release text, v1.9.0, still says that writers SHOULD use the underscore, as does `MIF/SPECIFICATION.md:1890` "`_semantic/decisions` in a concept, and the other way round. Writers SHOULD use the".
- mif-rs 0.22.0 treats both as equal: `mif-rs/crates/mif-core/src/namespace.rs:17` "assert_eq!(comparable_namespace(\"_semantic/harbors\"), \"semantic/harbors\");"
- A path below a declared one is not declared: `MIF/SPECIFICATION.md:2342` "under `namespaces`. A path below a declared one is not declared by it: where"
- In a document, a namespace path allows letters, digits, `_` and `-` between slashes: `MIF/schema/mif.schema.json:82` "^[a-zA-Z0-9_-]+(/[a-zA-Z0-9_-]+)*$"
- In the corpus, a `type_hint` must agree through the chain: `ontologies/docs/reference/ontology-corpus.mdx:247` "A `type_hint` that it states must be the one its ancestors declare: a rule of this corpus, stricter than MIF"

### Inferences
- New work should write `semantic/...` and `procedural/...`. That form is valid under MIF 1.7.0, 1.8.0 and 1.9.0 and under mif-rs 0.22.0, and it is the only form that the corpus will accept in future (a test there fails on the older form).
- The research question's phrase "namespace paths with the underscore prefix" describes the older form.

### Gaps
- NOT VERIFIED: the release version that will carry MIF ADR-038 and ontologies ADR-006.

## `mappings`: which properties, on which elements, and how are they used?

### Takeaway
Five SKOS properties are allowed, on entity types, relationships and attributes. **No ontology in the corpus uses them**, so there is no house precedent.

### Cited Findings
- The five keys: `exactMatch`, `closeMatch`, `broadMatch`, `narrowMatch`, `relatedMatch` (`MIF/SPECIFICATION.md:2466` "| `exactMatch` | Means the same |", table 2464-2470). No other key: `MIF/schema/ontology/ontology.schema.json:419` "additionalProperties": false
- Where: `MIF/SPECIFICATION.md:2461` "An entity type, a relationship, and an attribute (a field of an entity type or of a trait) MAY"
- Values are lists with at least one full address, `http(s)://` or `urn:`: `MIF/SPECIFICATION.md:2472` "Each key takes a list of full addresses, never a short form such as `schema:height`."; pattern at `MIF/schema/ontology/ontology.schema.json:435` "^(https?://|urn:)"
- Not in relationship `metadata` keys: `MIF/schema/ontology/ontology.schema.json:290` "not": { "required": ["mappings"] }
- The schema does not define `mappings` on the ontology itself, a namespace or a trait as a whole.
- Mappings do not affect a check: `MIF/SPECIFICATION.md:2511` "attribute. Mappings change nothing for a concept: a check (§4.3) does not read them, and two". The mif-rs test agrees: `mif-rs/crates/mif-ontology/tests/check.rs:335` "fn mappings_change_nothing_for_a_record() {"
- Use in the corpus: a search for `mappings` and the five keys in all 30 YAML files finds only the namespace `control-mappings` in regulatory-legal.
- Ontologies record their sources with other keys: `source_vocab`, `source_class`, `prior_art`, `disposition`, for example `ontologies/ontologies/software-security.ontology.yaml:336` "source_vocab: NIST SP 800-53 Rev.5". MIF's schema does not define these keys; the corpus validator allows them by name: `ontologies/scripts/validate-ontologies.py:49` "{\"abstract\", \"disposition\", \"prior_art\", \"source_class\", \"source_vocab\"}". The JSON-LD export does not carry them (they are not in `CARRIED`, `MIF/scripts/yaml2jsonld.py:42` "CARRIED = {").

### Inferences
- `ai-rules` could be the first corpus ontology with `mappings`. Each address must be checked against the outside vocabulary, because no MIF tool checks that a term exists.

### Gaps
- Which outside terms fit is a question for the web research, not for this part.

## `subtype_of`, and what extending engineering-base or enterprise-architecture brings in

### Takeaway
A subtype must repeat every required field of its parent, and in mif-rs it does **not** inherit the parent's attributes or traits: it must declare again what it uses. Extending an ontology brings in everything of its chain, with no way to choose.

### Cited Findings

**Rules**
- `MIF/SPECIFICATION.md:1317` "Every parent MUST resolve to a declared entity type — in this ontology, or in"
- `MIF/SPECIFICATION.md:1319` "A subtype's `required` set MUST include every `required` field of each parent"
- `MIF/SPECIFICATION.md:1320` "A subtype SHOULD add, not retype, parent fields (retyping is"
- `MIF/SPECIFICATION.md:1322` "The `subtype_of` graph MUST be acyclic, and a type cannot be its own subtype."
- At least one parent, no repeats (`MIF/schema/ontology/ontology.schema.json:171` "minItems": 1).
- The effect is on relationship ends: `MIF/SPECIFICATION.md:1303` "`from`/`to` names a parent type also admits any of its subtypes."
- The corpus validator enforces the required set: `ontologies/scripts/validate-ontologies.py:462` "(a subtype must require at least the parent's)"
- mif-rs uses `subtype_of` only for relationship ends (`mif-rs/crates/mif-ontology/src/resolved.rs:402` "The entity type `name` and all that it is a subtype of, directly or"). It builds the attributes from the type's own schema and its own traits: `mif-rs/crates/mif-ontology/src/check.rs:630` ".properties()" and `mif-rs/crates/mif-ontology/src/check.rs:637` "let of_traits = ontology.trait_fields(name);"
- EXPERIMENT: `sub-policy` with `subtype_of: [policy]`, own field `name` only. A document with `policy_name` and `scope` gave `undeclared-attribute` for both. mif-cli did not report that the subtype lacks the parent's required `policy_name`.

**What extending brings in** (`MIF/SPECIFICATION.md:2246` "An ontology inherits the namespaces, entity types, traits, relationships and")

| Extends | Chain, from `mif-cli ontology resolve` | Own types and relationships of each part |
| --- | --- | --- |
| mif-base, shared-traits | mif-base -> shared-traits | 0 types; relates-to, supersedes, derived-from, conflicts-with; all traits above |
| engineering-base | mif-base 2.1.0 -> mif-generic 1.1.0 -> shared-traits 1.0.1 -> engineering-base 0.4.0 | mif-generic: 5 types (concept, person, organization, technology, file). engineering-base: 10 types, and depends-on-component, implements, governs, attests |
| enterprise-architecture | mif-base -> shared-traits -> mif-generic -> engineering-base -> regulatory-legal 0.4.0 -> enterprise-architecture 0.4.1 | all of the above, and regulatory-legal: 18 types, 10 relationships; enterprise-architecture: 14 types, 24 relationships |

- engineering-base extends three: `ontologies/ontologies/engineering-base.ontology.yaml:26` "- mif-generic     # technology"
- enterprise-architecture extends regulatory-legal: `ontologies/ontologies/enterprise-architecture.ontology.yaml:31` "- regulatory-legal   # legal-act, obligation, contract, authority"
- engineering-base narrows the core type `implements` to component as source for its whole chain (see the experiment above). A child can widen it: `MIF/SPECIFICATION.md:2308` "`from` or `to` is one: it takes away an inherited limit (§10.8.8)."
- Discovery patterns are inherited too, but `enabled` is not: `MIF/SPECIFICATION.md:2362` "`enabled` and `confidence_threshold` are not inherited. Those of the ontology that a"
- The how-to calls two ontologies the foundations: `ontologies/docs/how-to/add-a-domain-ontology.md:79` "corpus foundations are `mif-base` (the knowledge triad and core traits) and"
- engineering-base describes who it is for: `ontologies/ontologies/engineering-base.ontology.yaml:12` "# and never auto-applied to non-engineering domains (biology, agriculture, legal). A"

### Inferences
- Names that `ai-rules` cannot use without replacing an ancestor's type, if it extends engineering-base: component, architectural-decision, design-pattern, delivery-metric, engineering-practice, process-discipline, control, artifact, policy, provenance, concept, person, organization, technology, file. With enterprise-architecture also constraint, standard, goal, role, resource, obligation, authority, contract and the rest.
- If a rule were a subtype of `constraint`, it must require name, statements, constraint_type and hardness. If a subtype of `policy`, it must require policy_name.
- If only `technology` is needed, mif-generic gives it without the ten engineering types.

### Gaps
- The specification does not say in clear words whether a subtype inherits attributes. "SHOULD add, not retype" can be read either way. The mif-rs result is measured; the result of MIF's own `okf_validate.py` is NOT VERIFIED.

## Property schemas, and how strict is the check?

### Takeaway
Attribute definitions can use any JSON Schema 2020-12 keyword, and mif-rs enforces them, including nested `additionalProperties: false`. An unknown attribute in the entity block is never refused by `check_entity`; `ontology check` gives a warning, or an error with `--strict`.

### Cited Findings

**In a property**
- The MIF schema lists type, description, format, pattern, items, enum and mappings for a property (`MIF/schema/ontology/ontology.schema.json:375` "propertySchema"), and does not forbid others: it has no `additionalProperties: false` there.
- The specification for metadata keys: `MIF/SPECIFICATION.md:2407` "and `format`, `enum`, and other keywords of JSON Schema can limit the value further."
- The corpus validator accepts all 2020-12 keywords and `x-` keys, and refuses others: `ontologies/scripts/validate-ontologies.py:53` "# The keywords of JSON Schema 2020-12, for the attributes of entity types and traits, by"
- Existing use of nested objects with `required`, and of `minItems` and `uniqueItems`: `ontologies/ontologies/enterprise-architecture.ontology.yaml:278` "minItems: 1"; `ontologies/ontologies/enterprise-architecture.ontology.yaml:327` "uniqueItems: true". No corpus ontology uses `additionalProperties`.
- EXPERIMENT, `mif-cli ontology check` reported each of these as the error `wrong-value`: `pattern`, `enum`, `minItems`, `minLength`, `format: date` on a trait field, and an extra key in a nested object with `additionalProperties: false`.

| Keyword | In an attribute | At the top of the type's `schema` |
| --- | --- | --- |
| enum, pattern, minItems, uniqueItems, minLength, nested `properties` and `required` | Works | not relevant |
| `additionalProperties: false` | Works for a nested object | **Not applied**, with a note |
| `required`, `properties` | Work | Work |
| other keywords (`if`, `allOf`, `oneOf`, ...) | Any keyword of the engine | **Not applied**, with a note |

**At the top of the type**
- `check_entity` always allows more: `mif-rs/crates/mif-ontology/src/entity_type.rs:173` "\"additionalProperties\": true,". Test: `mif-rs/crates/mif-ontology/src/entity_type.rs:304` "fn undeclared_attributes_are_allowed() {"
- `mif-rs/crates/mif-ontology/src/entity_type.rs:134` "Any other keyword a type's `schema` carries is not applied: a `$defs`"
- `ontology check` names what it leaves out: `mif-rs/crates/mif-ontology/src/check.rs:286` "the keyword '{key}' in the schema of the entity type '{}' is not checked"
- EXPERIMENT output: "note: the keyword 'additionalProperties' in the schema of the entity type 'probe-rule' is not checked, in the ontology 'probe'"

**Unknown entity attributes**
- `OntologyCheck` gives `undeclared-attribute` (`mif-rs/crates/mif-ontology/src/check.rs:608` "neither the entity type '{name}' nor one of its traits defines '{key}'"). It is a warning unless strict: `mif-rs/crates/mif-ontology/src/check.rs:134` "Self::UndeclaredAttribute | Self::UndeclaredMetadata | Self::UndeclaredNamespace"
- `name`, `entity_type` and `entity_id` are always allowed: `mif-rs/crates/mif-ontology/src/check.rs:26` "[\"name\", \"entity_type\", \"entity_id\"]"
- `check_entity` does not look at trait fields: `mif-rs/crates/mif-ontology/src/resolved.rs:468` "the type add is not checked here." Only `OntologyCheck` does.
- `mif-cli validate` does not check the entity against the ontology. EXPERIMENT: it called the document with seven ontology problems "valid". The canonical schema leaves the block open: `MIF/SPECIFICATION.md:1451` "The MIF schema checks only the three fields in the table. All fields are in the JSON-LD"

**Unknown keys in the ontology file itself**
- mif-rs accepts them silently: `mif-rs/crates/mif-ontology/src/entity_type.rs:7` "Parsing is deliberately tolerant (only `name` is required, unknown keys". EXPERIMENT: `made_up_section`, `made_up_key`, and the 1.9.0 keys `inverse` and `weight` gave no message.
- The corpus validator refuses them: `ontologies/scripts/validate-ontologies.py:330` "unknown key"
- The JSON-LD exporter must name what it drops: `MIF/SPECIFICATION.md:2031` "export MUST name each key that it does not carry, and where the key stands. In `yaml2jsonld.py`"

**All problems that a check must report** are in the table at `MIF/SPECIFICATION.md:451` "| Problem | Severity |" (to line 466).

### Inferences
- A tool that wants strict rules must call `OntologyCheck` (or `ontology check --strict`), not `check_entity` and not `validate`.
- Conditions across attributes, such as "a locked rule needs a reason", cannot be written so that mif-rs applies them, because `if`/`then` at the top of a type is ignored. The rules tool would have to check them.
- The one-statement limit cannot be expressed except by a string attribute (for example with `maxLength`). JSON Schema cannot count sentences reliably.

### Gaps
- None for the released binary.

## The exact frontmatter of an entity document

### Takeaway
MIF needs `id`, `type`, `created` and a body. For the ontology check, add `ontology.id`, and `entity` with `name` and `entity_type`; `type` must equal the `base` of the entity type.

### Cited Findings
- Level 1: `MIF/SPECIFICATION.md:2777` "`id` (UUID), `type`, `created` frontmatter fields and a non-empty Markdown body"
- `ontology`: only `id` is required; `version` is a semantic version or `latest`; `uri` is optional (`MIF/SPECIFICATION.md:390` "| `id` | REQUIRED | String |"). No further keys except `@type` (`MIF/schema/mif.schema.json:624` "OntologyReference").
- Without a `version`, the document says nothing about one; a version other than the loaded one is an error; `latest` always fits: `MIF/SPECIFICATION.md:454` "`ontology.version` is another version than the one loaded. `latest` fits every version | Error"
- `entity`: `MIF/SPECIFICATION.md:1431` "| `name` | REQUIRED | String | Human-readable name |"; `entity_type` and `entity_id` are optional.
- `type` must match: `MIF/SPECIFICATION.md:456` "The concept's `type` is not the `base` of its entity type | Error"
- `namespace` is recommended, and one that the chain does not declare is a warning, or an error in strict mode (`MIF/SPECIFICATION.md:462` "No ontology of the chain declares the concept's namespace").
- Relationships stand in the frontmatter and are mirrored in the body under `## Relationships`: `MIF/SPECIFICATION.md:1668` "The frontmatter `relationships[]` array is authoritative; the body links are its OKF-legible mirror."
- Conformance levels grade a tool and not a document: `MIF/SPECIFICATION.md:2772` "The levels grade implementations, not documents."
- Note that some older corpus documents lack a declared namespace or name an old version. The ADR-001 file fails `ontology check` with `version-mismatch` (it names mif-docs 1.0.0, and 1.2.0 is there). It is not a good model.

**A real, complete file**, the smallest one with a policy: `mif-rs/fixtures/corpus/board/policies/storage-standard-2025.md` (all 33 lines)

```markdown
---
id: "37d48e8c-225b-569b-8059-fc2bea31a448"
type: "semantic"
created: "2024-12-15T09:00:00Z"
modified: "2024-12-15T09:00:00Z"
namespace: "board/policies"
title: "Storage Standard 2025"
summary: "Store seed at ten percent moisture."
tags:
  - "policy"
temporal:
  "@type": "TemporalMetadata"
  validFrom: "2025-01-01T00:00:00Z"
  validUntil: "2026-02-01T00:00:00Z"
  recordedAt: "2024-12-15T09:00:00Z"
provenance:
  "@type": "Provenance"
  sourceType: "user_explicit"
  trustLevel: "moderate_confidence"
  confidence: 0.8
ontology:
  "@type": "OntologyReference"
  id: "seed-library"
  version: "0.1.0"
entity:
  name: "Storage Standard 2025"
  entity_type: "policy"
  status: "superseded"
---

# Storage Standard 2025

Seed is stored at 10 percent moisture or less, in paper, at 8 degrees.
```

- EXPERIMENT: checked against its own ontology it has 0 errors and 1 warning, because `seed-library` does not declare the namespace `board/policies`.
- A richer example with many entity attributes and `version: latest`: `MIF/docs/examples/memories/agriculture/soil-profile-example.md` lines 1-54. EXPERIMENT: 0 errors against the corpus; 3 warnings for link targets that are not in that folder.

### Inferences
- `modified`, `title`, `summary`, `tags` and `temporal` are useful for a rule but are not required.

### Gaps
- None.

## Preferences and rules: which base type?

### Takeaway
MIF says clearly that a preference is semantic. For a rule it is not clear: conventions and "should always" are sent to `procedural/patterns`, but the base type procedural is defined as how-to knowledge, and nearly every policy or constraint type in the corpus is semantic.

### Cited Findings

**Preference: semantic**
- `MIF/SPECIFICATION.md:341` "Declarative knowledge about the world—facts, concepts, decisions, preferences, and relationships between entities."
- `ontologies/ontologies/mif-base.ontology.yaml:41` "User preferences, settings, configuration choices"
- `MIF/profiles/ai-memory/SPECIFICATION.md:282` "a preference is a known fact"
- Example file: `MIF/profiles/ai-memory/examples/level-1-minimal.md:5` "namespace: _semantic/preferences"
- The migration guide: `MIF/docs/MIGRATION-GUIDE.md:426` "return (\"semantic\", \"_semantic/preferences\")"

**Rule: signs for procedural**
- `ontologies/ontologies/mif-base.ontology.yaml:66` "Code conventions, best practices, testing strategies"
- `ontologies/ontologies/mif-base.ontology.yaml:159` "\\bshould always\\b|\\balways use\\b" goes to `_procedural/patterns` (line 160).
- `ontologies/ontologies/mif-base.ontology.yaml:161` "\\bconvention\\b|\\bbest practice\\b" goes to `_procedural/patterns` (line 162).
- `security-policy` has base procedural (above).

**Rule: signs for semantic**
- `MIF/SPECIFICATION.md:345` "How-to knowledge—runbooks, migration guides, code patterns, and step-by-step processes. These concepts describe \"how to do\" something."
- MIF's own example of a policy is semantic: `MIF/examples/semantic/rate-limit-policy.md:3` "type: semantic", in `MIF/examples/semantic/rate-limit-policy.md:6` "namespace: _semantic/policies"
- constraint, standard, policy, control, engineering-practice, process-discipline, design-pattern, data-quality-rule, data-governance-policy, golden-path and obligation all have base semantic.
- engineering-base puts patterns under semantic too: `ontologies/ontologies/engineering-base.ontology.yaml:36` "patterns:" below `semantic`.

**What binds, and what only suggests**
- A type has exactly one base, and a document's `type` must equal it (above).
- A discovery pattern only suggests: `MIF/SPECIFICATION.md:2092` "Ontologies can define patterns for suggesting entity types:"
- The link between a namespace and a type is not enforced: `MIF/SPECIFICATION.md:511` "namespace and an extended type is a convention: concepts about incidents are"
- `type` wins over the namespace, and SHOULD match it: `MIF/SPECIFICATION.md:1883` "`type` is authoritative for the base knowledge type. A base-type prefix SHOULD match it:"

### Inferences
- If rules and preferences are **one** entity type, they share one base. Semantic is then the choice with the most support, because the specification names preferences as semantic and most rule-like types are semantic. A semantic document should then not sit in `procedural/patterns`, so the ontology would declare a semantic namespace of its own.
- If they are **two** types, a preference is semantic with `semantic/preferences` ready to use. A rule could be procedural (following mif-base's patterns) or semantic (following the corpus types). MIF does not settle it. The owner has to decide.
- A one-statement rule states what must hold and has no steps. By the wording of section 4.2 that is closer to declarative knowledge than to "how to do".

### Gaps
- No text in MIF or the ontologies speaks about instructions to an AI assistant.

## Where must an ontology that is not in the published corpus live so that mif-rs loads it?

### Takeaway
In the bundle's `.mif/ontologies/`, or in a folder that the caller names with `--ontologies-dir` or `ontologies_dir`. The parents must be there as well: mif-rs contains no ontologies and has no user-level folder.

### Cited Findings
- `mif-rs/crates/mif-resolve/src/ontologies.rs:14` "const BUNDLE_ONTOLOGIES: &str = \".mif/ontologies\";"
- `mif-rs/crates/mif-resolve/src/ontologies.rs:30` "Reads the definitions that the bundle at `root` keeps in"

| Way | Which files are read |
| --- | --- |
| `.mif/ontologies/` of the bundle, top level | every `*.yaml` and `*.yml` |
| folders beneath it, not hidden | only files named `*.ontology.yaml` or `*.ontology.yml` (`mif-rs/crates/mif-resolve/src/ontologies.rs:128` "ends_with(\".ontology\")") |
| links that lead out of the bundle | not followed (`mif-rs/crates/mif-resolve/src/ontologies.rs:34` "No link out of the bundle is followed further down either.") |
| `--ontologies-dir DIR` | `*.yaml` and `*.yml` directly in DIR (`mif-rs/crates/mif-ontology/src/lib.rs:672` "(non-recursive)") |

- EXPERIMENT: files only in a subfolder of `--ontologies-dir` gave `no-ontologies`.
- `mif-cli ontology check` has to be given the folder. `validate --resolve`, `resolve`, the MCP tools `resolve_identifier` and `check_document_set`, and `mif-retrieval index` use the bundle's folder (`mif-rs/crates/mif-cli/src/main.rs:107` "Defaults to `.mif/ontologies` in the bundle, if it is there.").
- A library can pass its own file list: `mif-rs/crates/mif-ontology/src/lib.rs:713` "Loads the ontology definition files at `paths`, for a caller that finds"
- Not vendored: `mif-rs/crates/mif-ontology/README.md:8` "Ontology content itself is not vendored"
- Missing parent: EXPERIMENT gave the error `ontology-not-found at ontology.extends[0]`, and undefined names are then no longer reported.
- Two files with one ontology id in a folder are refused: `mif-rs/crates/mif-ontology/src/lib.rs:611` "are an [`OntologyError::DuplicateOntologyId`]".
- MIF names three sources in order: built-in base, user, project (`MIF/SPECIFICATION.md:2115` "2. User ontology (an implementation-defined per-user location, e.g.", `MIF/SPECIFICATION.md:2117` "3. Project ontology (`.mif/ontologies/` at the bundle root; see §10.8.1)"). A search of the mif-rs source found no code for the first two.
- An ontology published elsewhere can state its own address in `base_uri`: `MIF/SPECIFICATION.md:2529` "An ontology that is published elsewhere MAY state an address of its own in"

### Inferences
- A rules server has to ship `ai-rules` with every ontology of its chain, and load them with `load_definitions_from_dir` or `load_definitions_from_files`.
- With several layers, only one copy of each ontology id may reach the loader, or it stops with an error.

### Gaps
- NOT VERIFIED: how the planned OCI content loader of the template places files. That is outside this part.

## Which MIF version does mif-rs 0.22.0 vendor, and why does MIF's VERSION.json differ?

### Takeaway
mif-rs 0.22.0 vendors MIF **1.8.0**, and its README is right. The local `MIF/VERSION.json` says 1.7.0 only because the local checkout stands at the v1.7.0 commit. MIF has since released 1.8.0 and 1.9.0.

### Cited Findings
- `mif-rs/crates/mif-schema/src/schemas/VENDOR.json:2` "\"mifSpecVersion\": \"1.8.0\""; the same at tag v0.22.0.
- `mif-rs/crates/mif-schema/src/lib.rs:29` "pub const MIF_SPEC_VERSION: &str = \"1.8.0\";"
- `mif-rs/README.md:59` "| 0.22.0 | 1.8.0 |"
- `MIF/VERSION.json:4` "\"specification\": \"1.7.0\""

| MIF ref | Commit | `specification` | ontology schema | mif schema |
| --- | --- | --- | --- | --- |
| local HEAD = tag v1.7.0 | 2d9d07a | 1.7.0 | 1.2.0 | 1.3.0 |
| tag v1.8.0 | 088e930 | 1.8.0 | 1.3.0 | 1.3.0 |
| tag v1.9.0 | 428a1ac | 1.9.0 | 1.4.0 | 1.4.0 |
| origin/main | 316e5df | 1.9.0 | 1.4.0 | 1.4.0 |

- The vendored ontology schema is byte for byte that of tag v1.8.0 (sha256 `007d53fc...ef6790`, also in the 1.8.0 mirror inside tag v1.9.0). The vendored `mif.schema.json` equals the 1.8.0 mirror (sha256 `f5ca3581...6b29c2`).
- Tag times: v1.7.0 2026-12-30 14:04, v1.8.0 18:05, v1.9.0 22:48, mif-rs v0.22.0 2026-12-31 01:06 (all -0500). So 1.9.0 was already tagged when mif-rs 0.22.0 was.
- What the ontology schema gains after 1.7.0: `phrases` in 1.8.0 (`MIF@origin/main:CHANGELOG.md:86` "- **An ontology can hold the ordinary words for a relationship**, in the new optional field"); `inverse`, `weight`, `discovery.strategies` and `discovery.description` in 1.9.0.
- mif-rs 0.22.0 does not refuse the 1.9.0 keys, and does not check them (EXPERIMENT above).
- The specification sections cited in these notes are from 1.7.0. I read the difference to `origin/main`. It adds keys and checks, and it reverses the namespace spelling. The rules on entity types, traits, `subtype_of` and `mappings` that I cite are the same.

### Inferences
- An ontology for use with mif-rs 0.22.0 should use only keys of the 1.8.0 schema, if every key is to be checked by the tool.
- Ontology versions in documents need care: at `origin/main` mif-base is 2.2.0, engineering-base 0.5.0, enterprise-architecture 0.5.0, against 2.1.0, 0.4.0 and 0.4.1 here. A document that names an exact version of a different copy gets an error.

### Gaps
- NOT VERIFIED: whether an open mif-rs change moves to MIF 1.9.0. I looked only at released files and local branch names.

## What must a new ontology file have, and what may it have?

### Takeaway
MIF itself asks for very little. The corpus asks for much more: a matching file name, generated files, an index entry and four passing checks.

### Cited Findings
- Must, by the schema: `ontology.id` and `ontology.version` (`MIF/schema/ontology/ontology.schema.json:11` "\"required\": [\"id\", \"version\"]"); each entity type needs `name` and `base`.
- May: `description`, `schema_url`, `base_uri`, `extends`; `namespaces`; `entity_types` with `description`, `traits`, `subtype_of`, `aliases`, `exemplars`, `negative_examples`, `mappings`, `schema`; `traits`; `relationships`; `discovery` (`MIF/schema/ontology/ontology.schema.json:7-226`).
- 2 to 5 exemplars are recommended (`MIF/schema/ontology/ontology.schema.json:188` "2-5 recommended"). Negative examples must be written by people: `MIF/schema/ontology/ontology.schema.json:197` "Must be human-curated, not auto-mined."
- To enter the corpus: YAML, `.ontology.jsonld`, `.context.jsonld` and the index, committed together: `ontologies/docs/how-to/add-a-domain-ontology.md:217` "Commit the YAML, both JSON-LD files, and the index; every ontology in the corpus carries"
- Four checks: `validate-ontologies.py`, `validate-namespaces.py`, `check-jsonld.py`, `gen-ontology-index.sh --check` (`ontologies/docs/how-to/add-a-domain-ontology.md:233` "python3 scripts/validate-ontologies.py").
- The exporter needs the whole chain: `MIF/SPECIFICATION.md:2549` "A tool that makes the export needs the whole chain to know these addresses. It MUST say so"

### Inferences
- The rule "negative examples must be human-curated" means that an agent may propose them, but the owner has to approve them.

### Gaps
- NOT VERIFIED: I did not run the corpus validators, because PyYAML is not installed for the system Python and I did not install anything.
