# Routing hint: unstructured

You judged that no preset explains the module. Probe the structure it
has, let Zoner count each target's cost, recommend, and let the human choose (a preset or
`custom` roles; the user's correction wins). What breaks the chosen target is baselined.

## 1. Probe what is there

Probe 3 to 8 claims ([hypotheses.md](hypotheses.md)): an unstructured module often still
has real boundaries (a `db` directory one layer uses, features that never import each
other). Kept claims become your candidate.

## 2. Rank the targets

Call `zoner_capture` with the module and up to 4 candidates of your own, each a module body
built from kept claims ([dossier.md](dossier.md) "Rank candidates"):

```json
{"action": "rank", "module": "<module>"}
```

Zoner forces each option on this module only (the applicable presets, your candidates
and, beside them, the **observed draft** of today's imports), compiles and evaluates it,
and returns exact numbers: how many of the module's files its roles map ("maps 333 of 684
files"), violations, the constraints they break, unmapped files and the top seams.
When the drafted target sets a preset parameter away from its default, the preset is
shown with it (`layered@1 (mode: relaxed)`): the counts are for that variant.

If triage shaped the module `empty`, rank still lists presets for its one or two files,
but there is nothing to migrate: follow [persona-greenfield.md](persona-greenfield.md)
and call `catalog` instead; a greenfield module takes no `goal`.

The list has two groups:

- **Fits this layout** (`fits: true`): maps at least half of the module's files
  (`min_coverage_permille`); fewest violations first, then fewest unmapped files.
- **Does not fit this layout** (`fits: false`, last): maps under half; its few violations
  only mean it checks little (`maps 0 of 8 files, 0 violations` enforces nothing). Never
  recommend one as if it fitted.

The observed draft has zero violations by construction: it describes the code and stops it
getting worse.

**Edges into unmapped files** (a seam such as `service→unmapped`) count in `zoner check`
too; mapping their targets to a role is usually the fix. Top seams are the largest classes
first (`src/utils → src/db (shared → persistence): 1 finding`), not the migration's order
(innermost role first); the listing names a seam's step when it differs ("migration step 3").

## 3. Recommend up to two, and ask target and goal in message (A)

Add what the numbers cannot see (the framework, the team's docs and goals, where the code
is heading). Recommend up to 2 options **from the group that fits**, saying why, in one
question with "leave it unchecked" as an option:

> `worker/`: **layered** (recommended: maps 52 of 55 files, 41 violations in 6 classes)
> or **hexagonal** (maps 49 of 55 files, 97 violations in 11 classes), or leave it
> unchecked for now?

**If no option fits**, say so plainly; do not dress up the closest one. Offer the closest
by coverage with goal `migrate` (moving files into its layout is the migration; rank offers
it only if it maps a file), your custom candidate or the observed draft, or leaving the
module unchecked.

The user picks; you never pick for them. Record the answer as a decision whose `id` is
the approval item `target:<module path>` (for example `target:worker`). "Leave it
unchecked" means `persona: "skipped"` for that module.

In the same message, ask what they want, and record it as the module's `goal`:

> `worker/`: **New code only** (existing violations are baselined and only shrink; new
> code must follow layered) or **Migrate the existing code** (the same, plus a plan I
> work through with you one approved step at a time)?

- **New code only** is `goal: "new_code_only"`.
- **Migrate the existing code** is `goal: "migrate"`: after acceptance, follow
  [migration.md](migration.md).

## 4. Verify the chosen target

Send the module with `persona: "unstructured"`, its `goal`, and the chosen `preset` (or
`custom: true` with the candidate's body in `architecture_yaml` and a claim per custom
constraint). Refine selectors only where a file is clearly in the wrong role (see the
language notes); do not reshape the target to fit the code.

With goal `new_code_only`, a target that maps under half of the module's files is the open
item `mapping:<module>` (too little mapped to check new code): refine the selectors, choose
`migrate`, or leave the module unchecked. With `migrate` the unmapped files are the
migration's subject: only a target mapping no production file is an open item.

For a preset target every class is `debt`, under one decision ("baseline all existing
violations in `worker/`"): an exception would hide the debt the target exists to pay
down. For a target derived from the code (your candidate, the observed draft), a class
may be `intended` with evidence ([dispositions.md](dispositions.md)).

## 5. Accept

The acceptance summary states the existing violations that become baseline debt; the
human acknowledges it. With `goal: "migrate"`, offer to start the plan ([migration.md](migration.md));
"continue the zoner migration" resumes it later.
