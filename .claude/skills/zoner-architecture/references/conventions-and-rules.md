# Conventions and code rules

Use this page to have Zoner also enforce the naming conventions and code-pattern rules the
repository already follows: during a first capture, or later on a captured repository
("learn more later"). The loop is the architecture's: claim, measure, keep or drop, then
one grouped approval and one acceptance. Zoner computes every number; you add meaning,
never counts.

Rules and conventions you write land at `warn`. They can reach `error` later only through
a support proof. Tell the user so.

## 1. Start from mined candidates or your own claims

- `zoner_capture` `survey` returns `candidates` and `mined`: claims Zoner mined from the
  facts with their numbers (for example "41 of 42 files named *Repository are in
  src/infra"). A mined claim is a hypothesis, not a statement of intent: read 1-2 of its
  samples, or ask the user, before you keep it.
- Your own claims come from declared intent: a README section, an ADR, a lint config.

## 2. Measure: a convention at verify, a rule with probe

A **convention** is one of `casing` (`target`, `case`), `affix` (`target`, `position`,
`word`) or `file_name` (`case`, optional `infix` and `extension`), with a `scope`:
`role:<role>` (a role of the dossier's architecture; `role:<module>.<role>` in the
partition form), `path:<dir>/**` or `repo`. Zoner measures it when you verify (step 6). It
needs at least 95% of at least 30 names; below that, verify refuses it with the measured
numbers. Do not argue with them: drop it, or narrow its scope. An accepted casing convention
replaces the inferred entries it would otherwise lose to (a role or a deeper directory inside
its scope); verify warns about one that only partly overlaps. In Go, check judges type and
file names only: a function convention over Go files measures nothing there, and verify says so.

A **code rule** is an envelope of kind `syntax`, `extract` or `metric` (graph constraints
never go here: put them in `architecture_yaml`). Probe it on a sample first:

```json
{"action": "probe", "claims": [{"id": "no-console-in-domain", "statement": "Domain code never calls console.log", "kind": "rule", "yaml": "id: team/no-console-in-domain\nlevel: code\nkind: syntax\nlanguage: typescript\nseverity: warn\nstatus: advisory\nprovenance: { source: user, lock_ref: null }\nfiles: [\"<module>/**\"]\nrule:\n  pattern: console.log($$$ARGS)\nmessage: \"console.log in domain code\"\nfix: Remove the console.log call or log through the logger port.\n"}]}
```

Write `severity: warn` and `status: advisory`: Zoner forces both on an agent rule (it lands
at warn) and never refuses the rule over them. A **metric** rule takes `metric` and
`threshold` with `report: always` (a ratchet cannot be proven on fixtures) and no `language`:

```json
{"action": "probe", "claims": [{"id": "small-functions", "statement": "Domain functions stay simple", "kind": "rule", "yaml": "id: team/small-functions\nlevel: code\nkind: metric\nseverity: warn\nstatus: advisory\nprovenance: { source: user, lock_ref: null }\nfiles: [\"<module>/**\"]\nmetric: cyclomatic\nthreshold: { max: 15, adaptive: false, report: always }\nmessage: \"{function} has cyclomatic complexity {value} (limit {threshold})\"\nfix: Split {function} into smaller functions.\n"}]}
```

A sampled verdict is at most `look_closer`. When the samples look right, probe the same
claim again with `"sample": false` (the whole scope) before you keep it.

## 3. Write the rule's fixtures from real code

Each rule carries 1-8 fixture files, each at most 8 KiB. Copy them from the repository;
never invent code:

- support samples (code that follows the rule) go in a file annotated
  `zoner-ok: <rule id>` on each line that must not be flagged;
- counterexamples (code the rule must flag) go in a file annotated
  `zoner-expect: <rule id>` on each flagged line.

A syntax rule needs at least 3 of each. Fixture paths are virtual; put them under the rule's `files` scope (`src/bad.ts` for `src/**`), never under a test-data directory (`fixtures/`, `testdata/`, `test_data/`): Zoner does not parse those files, so the rule reports nothing there.
Zoner runs the rule on them (gates G1 to G3) when you verify, and names the fixture and
line when a gate fails.

## 4. One claim per rule and per convention

Every rule and every convention needs an entry in `claims[]`: the target (`{"rule": <id>}`
or `{"convention": <key>}`, the key verify reports, such as
`affix:path:src/infra/**:file:suffix:repository`), a one-sentence rationale and 1-8
evidence citations (`path` and its first and last line). Zoner checks every citation and
records the file's hash. A rule or convention without a claim blocks acceptance.

## 5. Append or replace

- **Learn more later** (a captured repository: triage says `committed` `same` or
  `differs` and gives a `capture_hash`): **append mode**. Set `base.mode` to `append`,
  `base.capture_hash` to triage's `capture_hash` and `base.spec_hash` to its `spec_hash`.
  Leave `modules` and `architecture_yaml` out: append keeps them, byte for byte, and adds
  only your rules, conventions and new partitions with their claims and dispositions.
- **First capture** (or update mode): send the same `rules`, `conventions` and `claims`
  in the replace-mode dossier (no `mode`), together with the architecture.

## 6. Verify

```json
{"action": "verify", "dossier": {"schema": "zoner.dossier/2", "base": {"spec_hash": "<spec_hash>", "mode": "append", "capture_hash": "<capture_hash>"}, "rules": [{"id": "team/no-console-in-domain", "yaml": "id: team/no-console-in-domain\nlevel: code\nkind: syntax\nlanguage: typescript\nseverity: warn\nstatus: advisory\nprovenance: { source: user, lock_ref: null }\nfiles: [\"<module>/**\"]\nrule:\n  pattern: console.log($$$ARGS)\nmessage: \"console.log in domain code\"\nfix: Remove the console.log call or log through the logger port.\n", "fixtures": [{"path": "<module>/bad.ts", "code": "console.log(1); // zoner-expect: team/no-console-in-domain\nconsole.log(2); // zoner-expect: team/no-console-in-domain\nconsole.log(3); // zoner-expect: team/no-console-in-domain\n"}, {"path": "<module>/good.ts", "code": "logger.info(1); // zoner-ok: team/no-console-in-domain\nlogger.warn(2); // zoner-ok: team/no-console-in-domain\nconsole.error(3); // zoner-ok: team/no-console-in-domain\n"}]}], "conventions": [{"kind": "affix", "scope": "path:<module>/**", "target": "file", "position": "suffix", "word": "repository"}], "claims": [{"id": "c-no-console", "target": {"rule": "team/no-console-in-domain"}, "rationale": "The README says domain code logs only through the logger port.", "evidence": [{"path": "<evidence_path>", "lines": [1, 1]}]}, {"id": "c-repository-suffix", "target": {"convention": "<convention_key>"}, "rationale": "Every repository file carries this suffix, and the ADR names it.", "evidence": [{"path": "<evidence_path>", "lines": [1, 1]}]}]}}
```

Fix what the report names, at its pointer, and verify again:

- `ZONER_E_STALE_CAPTURE`: the accepted capture changed since you read it. Call
  `zoner_capture` `triage` again, copy its `capture_hash` into `base.capture_hash`, and
  verify again.
- `rule_gate_failed`: a fixture line the rule reports wrongly; fix the rule or the
  annotation. `rule_invalid`: the envelope, or an id another rule already has.
- `convention_below_threshold`: the measured numbers; drop or narrow it.
- `unknown_role`: the `role:` scope names no role; with several modules, role names are
  qualified (`role:frontend.ui`, not `role:ui`), and the fix lists them.
- `append_conflict`: the committed capture no longer verifies to the committed
  architecture; capture again in update mode, carrying these rules and conventions.

Classify each class of findings the new rules produce
([dispositions.md](dispositions.md)): `debt` (baselined at accept), `intended` (needs
evidence; the class's directory is excluded from the rule) or `unknown` (blocks
acceptance). `mapping` applies only to architecture classes.

## 7. One grouped question per set

Verify returns one approval group for the rules (`rules:*`) and one for the conventions
(`conventions:*`). Ask the user one question per set, listing each member with Zoner's
numbers, and record the answer as one decision whose id is the group id.

In append mode the accepted capture may already hold a `rules:*` or `conventions:*`
decision, and append never rewrites one (`already accepted with other content`). Then
record the answer under each new member's own id from verify (`rule:<id>`,
`convention:<key>`): it wins over the accepted group's answer.

## 8. Accept

Call `zoner_accept` with the dossier you last verified. In append mode the summary lists
only the additions and ends "Nothing else in .zoner/ changes." The user confirms through
the form, or runs the terminal command when the status is `needs_terminal`. Then tell the
user which files were written, that "N rules and M conventions now run at warn", to run
`zoner_check` (the new rules' existing findings are baselined), and to commit `.zoner/`.
