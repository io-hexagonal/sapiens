# Routing hint: established

You judged that one structure explains most of the module's imports. Capture it (a preset or `custom` roles; the user's correction wins), separate
real drift from mapping mistakes, and baseline the drift as debt.

## First moves

1. **Map the roles** from what the declared intent names (cite it) or the preset whose
   `layout_files` and `rank` fit best (`{"action": "rank", "module": "<module>"}`). Preset
   roles are vocabulary; else write custom roles from the survey's groups.
2. **Probe the boundaries** the team cares about: what the domain must not import, which
   way the layers point, which packages stay confined, no cycles. Dropped claims are not
   how this code works, whatever the preset says.
3. **Choose the form:** the preset whose constraints the kept claims are, or
   `custom: true` with the kept claims as constraints (explicit `id:`, a claim each).

## Verify, then refine the mapping

Send the module with `persona: "established"` and its `preset` (or `custom: true`). Check
that each role holds what its name says (coverage, samples), what no role selects
(usually a composition root, tests, scripts or generated code) and vacuous constraints (an
empty required role's selectors usually miss it). Fix selectors in `architecture_yaml`,
from the returned YAML, with the language notes' wiring:

- map the composition root (`main`, `cmd/*`, an app factory) as `bootstrap`, which may
  import everything;
- the draft's `test` role (no matrix row) selects each language's test, benchmark and
  example code; add a selector to it for a test helper it misses (a `test_support` crate,
  a `testing/` package) rather than mapping that code to a production role;
- give a package named differently from the preset's vocabulary an explicit `path:`
  selector.

Never widen a selector just to make a class disappear: if the import is real, it is
drift, not mapping.

## Dispositions and the goal

Most classes of a drifting module are `debt` ([dispositions.md](dispositions.md)).
Gather every `unknown` class and every approval item into the one approval interview
(message (B) in SKILL.md). When the debt is substantial (many classes, or a large share
of the module's files), you may also ask the `goal` question of
[persona-unstructured.md](persona-unstructured.md): new code only (the default,
`goal: "new_code_only"`) or migrate the existing code step by step (`goal: "migrate"`,
then [migration.md](migration.md)).

## Update mode

When an architecture is committed (`committed: same` or `differs`) and the user asks to
update it:

- set `base.spec_hash` to the triage `spec_hash` (verify fails with `ZONER_E_STALE_BASE` if
  the committed architecture changed meanwhile: triage again);
- survey and probe only what changed (new packages, unmapped files, a boundary to add or
  drop); a graph claim may use the committed roles by name;
- without `architecture_yaml`, Zoner keeps the committed body of each module whose preset
  and routing hint are unchanged and redrafts only the ones you change (and one whose
  committed selectors reach outside its directory); with it, start from `canonical_yaml`;
- list every module the committed capture checks (verify refuses a dossier that drops
  one); list it as `skipped` to stop checking it;
- the acceptance summary lists every change against the committed architecture; an update
  baselines only what was baselined, plus newly enabled `checks`. Tell the user what changes first.
