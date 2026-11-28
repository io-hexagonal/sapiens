# The dossier (`zoner.dossier/2`)

The dossier is the JSON object you send to `zoner_capture` (`verify`) and `zoner_accept`.
Zoner checks and caps every field, rejects unknown ones and computes every number itself:
send choices and reasons, never counts. The `dossier` input schema in `tools/list` wins
over this page.

## Fields

| Field | Type | Meaning |
|---|---|---|
| `schema` | string | `"zoner.dossier/2"`. |
| `depth` | string | The user's probe depth: `quick`, `standard` or `thorough`. From `standard` up, each claim citing a doc needs a probe under its id (else open item `probe:<id>`). |
| `base` | object | Which committed architecture this dossier starts from. |
| `base.spec_hash` | string or null | The triage `spec_hash` in update mode, else `null`. A mismatch is `ZONER_E_STALE_BASE`. |
| `base.mode` | string | `replace` (the default): the dossier describes the whole capture. `append` (with `base.capture_hash`) adds rules, conventions and partitions to an accepted capture and keeps the rest. |
| `modules` | list | The modules to check (triage's, or the partitions), at most 256. One left out is `skipped` (no rule, no approval item). In update mode list every module the committed capture checks, again or as `skipped`, or verify refuses the dossier. |
| `modules[].path` | string | The module's name from triage (`.` for a single-module repository, `p01`), its root (`packages/p01`), or a partition's `name`. |
| `modules[].persona` | string | The routing hint: `established`, `unstructured`, `greenfield` or `skipped`. It does not limit which fields the module may use. |
| `modules[].persona_reason` | string | Why: the cited evidence (intent, layout facts, probes). |
| `modules[].preset` | string | A preset reference such as `hexagonal@1`, for a module mapped to a preset. |
| `modules[].custom` | boolean | `true` for a module with its own roles instead of `preset` (any hint but `skipped`), from `architecture_yaml`, else the observed draft (below). Its classes may be `intended`; a preset imposed on an unstructured or greenfield module keeps every violation as debt. |
| `modules[].layout` | list | Required for a `greenfield` module with `custom: true`, and only there: 1 to 32 planned `{"role": "domain", "dir": "svc/internal/domain"}`, each `dir` repo-relative, inside the module, and absent or empty (the acceptance scaffolds them). |
| `modules[].language` | string | Required for `greenfield`: `typescript`, `javascript`, `python`, `rust` or `go`. Else optional, one of the module's triage languages. |
| `modules[].goal` | string | `new_code_only` or `migrate` ([migration.md](migration.md)): required for `unstructured`, optional for `established` (default `new_code_only`), not allowed otherwise. Both baseline every existing violation; `migrate` also records the migration plan. |
| `partitions` | list | Optional, at most 64: your own modules when triage's are not the real ones (a folder per team). They replace triage's; `modules[].path` names one. |
| `partitions[].name` | string | Lowercase words, `[a-z][a-z0-9_]*`. |
| `partitions[].select` | list | `path:<glob>` selectors (`path:src/billing/**`). A file two partitions select is a `partition_overlap` problem; files no partition selects stay unchecked. |
| `partitions[].reason` | string | Why these files are one module (shown to the human as agent-written). |
| `architecture_yaml` | string | Optional, at most 64 KiB: the full `.zoner/architecture.yaml` you want, usually the last `canonical_yaml` with your changes. Without it Zoner drafts one from the module choices. |
| `dispositions` | list | One entry per counterexample class you classify. |
| `dispositions[].class_id` | string | The verify report's class id, exactly. |
| `dispositions[].classification` | string | `intended`, `debt`, `mapping` or `unknown` ([dispositions.md](dispositions.md)). |
| `dispositions[].reason` | string | One or two sentences (shown to the human as agent-written). |
| `dispositions[].evidence` | list | For `intended`: `{"path": "docs/adr/0007-x.md", "lines": [12, 18]}` (1-based, inclusive); Zoner hashes the file. |
| `decisions` | list | Every question you asked the human and their answer. |
| `decisions[].id` | string | An approval item's own id from the report, exactly (`target:worker`, `preset:cli`, `exception:<id>`); a group id (below) for a whole group; otherwise a short id of yours (`d1`), without `*`. |
| `decisions[].question` | string | The question as you asked it. |
| `decisions[].answer_relayed` | string | The user's answer, verbatim (a record, not the acceptance). |
| `claims` | list | Why each custom constraint, rule and convention holds. A `custom:` item without one is `rationale_missing` (blocks `ready_to_accept`); a rule or convention without one is refused. |
| `claims[].id` | string | A short id you choose (`c1`). |
| `claims[].target` | object | One of `{"constraint": "<subject>"}`, `{"rule": "<id>"}` or `{"convention": "<key>"}` (key below). |
| `claims[].target.constraint` | string | The subject of its `custom:` item (prefix optional): `<module>/<rule id>` (`api/arch/no-db-in-domain`) or `<module>/matrix/<from>-><to>`. Give your constraints explicit `id:` values. |
| `claims[].rationale` | string | Why it holds, at most 500 characters (shown as agent-written). |
| `claims[].evidence` | list | 1 to 8 citations, like a disposition's, of lines showing the decision (ADR, README, code). A doc is "declared, not observed" until a probe under the claim's id measures it: `holds`, `untested` or `doc_drift` (approval `drift:<id>`: debt, an intended exception, or a wrong doc?). |
| `rules` | list | Code rules you wrote, at most 32: `{id, yaml, fixtures}`. `id` is `<family>/<name>`, a family of your own (not `zoner` or built-in); `yaml` is a `.zoner/rules/` envelope of kind `syntax`, `extract` or `metric` (graph constraints go in `architecture_yaml`); `fixtures` are 1 to 8 annotated files (`zoner-expect: <id>` / `zoner-ok: <id>`, ≤ 8 KiB each). Zoner caps them at `warn`, gates each G1-G3 on its fixtures and runs it here: its findings are classes to disposition (not `mapping`). A syntax/extract one matching nothing needs `example: {path, text}` it matches. |
| `checks` | object | `{enable: [...]}`: opt-in families to run (verify's `EXTRA CHECKS`); omit to keep the committed ones. |
| `accept_inert` | list | `INERT` ids the user keeps as documentation. |
| `conventions` | list | Naming conventions, at most 64: `{kind: casing, scope, target, case}`, `{kind: affix, scope, target, position, word}` or `{kind: file_name, scope, case, infix?, extension?}`; `scope`: `repo`, `role:<role>` or `path:<dir>/**`; `case`: `snake-case`, `screaming-snake-case`, `camel-case`, `pascal-case`, `kebab-case` or `lower`. Below 95% of at least 30 names it is refused. Its claim's key is `casing:<scope>:<target>:<case>`, `affix:<scope>:<target>:<position>:<word lowercased>` or `file_name:<scope>:<case>:<infix or ->:<extension or ->`. |

## Observed draft and rank candidates

- **Observed draft.** Any `custom: true` module or partition with code and no
  `architecture_yaml` is drafted from today's non-test imports: one role per directory,
  each allowed what it imports now (`allow_only`), plus `acyclic` without cycles
  (`draft_source: "observed"`). Remove the imports you think are accidents, send it back
  as `architecture_yaml` and verify again to see their cost. Every kept constraint needs a
  claim; one decision `custom:<module>/*` approves the group.
- **Rank candidates.** When no preset fits, write up to 4 module bodies of your own and
  rank them beside the observed draft and the presets. Each `architecture_yaml` holds only
  that module's `roles` and `constraints`, with `path:` selectors relative to the module
  root. Zoner counts each one exactly; a body that does not compile comes back as a row
  with its problem, and the others are still ranked:

```json
{"action": "rank", "module": "<module>", "candidates": [{"id": "core-shell", "statement": "core logic never imports the shell", "architecture_yaml": "roles:\n  - {name: core, select: [\"path:src/core/**\"]}\n  - {name: shell, select: [\"path:src/shell/**\"]}\nconstraints:\n  - forbid: {from: core, to: shell}\n"}]}
```

## Decision ids for groups

One decision may decide a group of approval items (verify's `approval_groups`, and
`APPROVAL GROUP` lines in its text):

| Group id | Decides |
|---|---|
| `custom:*`, `removed:*`, `exception:*` | every custom constraint, removed template constraint or exception |
| `custom:<module>/*`, `removed:<module>/*`, `exception:<module>/*` | those of one module (`custom:api/*`) |
| `drift:*` | every doc drift item |

The partitions are one approval item, `partitions`, whatever their number (verify lists
each with its file count). The rules are one group, `rules:*`, and the conventions one,
`conventions:*`, each listed with what Zoner measured.

Accepted rules and conventions land at `warn`.

- A custom or removed constraint's id names the rule `zoner check` reports:
  `custom:<module>/<rule id>` (`custom:./arch/forbid-d6edfe3b`), or `removed:<module>/<rule id>`.
- An id ending in `*` that names no group of the report is `unknown_group`.
- The group id must cover exactly what the question asked about (`custom:api/*`, never
  `custom:*`, for one module's items).
- High-risk items (big, wide or guarded exceptions, doc drifts, Ask and Floor) may be
  decided by their group, but name each in its question: the acceptance summary lists
  every item with the decision that decided it.

## Example

```json
{
  "schema": "zoner.dossier/2",
  "base": {"spec_hash": null},
  "modules": [
    {"path": "api", "persona": "established", "persona_reason": "docs/adr/0003 states hexagonal", "preset": "hexagonal@1"},
    {"path": "worker", "persona": "unstructured", "persona_reason": "no declared intent; probes keep no boundary", "preset": "layered@1", "goal": "migrate"}
  ],
  "dispositions": [
    {"class_id": "<from the verify report>", "classification": "debt", "reason": "web handlers query the db directly; no doc says this is intended"}
  ],
  "decisions": [
    {"id": "d1", "question": "Capture api/ as hexagonal and baseline its 7 violations?", "answer_relayed": "yes"},
    {"id": "target:worker", "question": "worker/: layered or hexagonal, or leave it unchecked?", "answer_relayed": "layered"},
    {"id": "d2", "question": "worker/: new code only, or migrate the existing code step by step?", "answer_relayed": "migrate"},
    {"id": "custom:api/*", "question": "Keep the 4 custom constraints of api/ as listed?", "answer_relayed": "yes"}
  ],
  "claims": [
    {"id": "c1", "target": {"constraint": "api/arch/no-db-in-domain"}, "rationale": "ADR 0003 keeps the database out of the domain", "evidence": [{"path": "docs/adr/0003-hexagonal.md", "lines": [8, 14]}]}
  ]
}
```

With partitions, the modules are the partitions:

```json
{
  "schema": "zoner.dossier/2",
  "base": {"spec_hash": null},
  "partitions": [
    {"name": "billing", "select": ["path:src/billing/**", "path:src/invoices/**"], "reason": "the billing team owns both"},
    {"name": "catalog", "select": ["path:src/catalog/**"], "reason": "the catalog team owns it"}
  ],
  "modules": [
    {"path": "billing", "persona": "established", "persona_reason": "hexagonal; docs/adr/0004", "preset": "hexagonal@1"},
    {"path": "catalog", "persona": "unstructured", "persona_reason": "no preset fits", "custom": true, "goal": "new_code_only"}
  ],
  "architecture_yaml": "<last canonical_yaml, with catalog's roles and constraints>",
  "decisions": [
    {"id": "partitions", "question": "Use billing (src/billing, src/invoices) and catalog (src/catalog) as the modules?", "answer_relayed": "yes"}
  ]
}
```
