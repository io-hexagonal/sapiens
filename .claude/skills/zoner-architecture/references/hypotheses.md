# The hypothesis loop

You find a module's architecture by stating claims about it and letting Zoner count them
(milliseconds, not your tokens). Read code only where Zoner's counts are ambiguous, and then
only the samples Zoner returns.

## Cost tiers

| Tier | Call | What you get |
|---|---|---|
| T0 | `triage`, then `survey` (one or two calls) | Modules, then the survey fields (§1): import matrix, preset vocabulary, mined claims |
| T1 | `census`, then `probe` (at most 16 claims per call) | Counts and seeded samples per group; per claim a verdict, its counts and counterexample classes |
| T3 | Your own Read tool | Only the class samples a `probe` returned: at most 12 sample files per module |
| T4 | `verify`, then the human's acceptance | Zoner proves and records what the human accepted |

## 1. Survey (T0)

`survey`'s `scope` is a module path or root, a directory or a selector (none: the whole
repository); fields in [triage.md](triage.md) "Survey fields". For your own grouping pass
`groups`, with repository-relative selectors (the module's `root` in front):

```json
{"action": "survey", "scope": "<module>", "groups": [{"name": "domain", "select": ["path:<root>/src/domain/**"]}, {"name": "adapters", "select": ["path:<root>/src/adapters/**"]}]}
```

## 2. Hypothesise

Write **3 to 8 claims per module** (`id` lowercase, such as `c1-domain-pure`; a
one-sentence `statement`) from:

- the survey's numbers: a pair of groups that never import each other is a `forbid` or
  `independent` candidate; one-way imports suggest `layers`; a package one group uses alone
  is a `purity` candidate; a `mined` candidate is a claim body you may probe as is;
- the preset `vocabulary` (role names, where files sit), never as an answer;
- what the declared-intent files say (hypotheses: probe each under its claim's id).

Prefer claims that would matter to the team if broken.

## 3. Census (T1)

When a claim needs a number the survey does not give, count it first (`census`). `fact` is
`file`, `symbol`, `export`, `annotation`, `impl`, `import`, `identifier` or
`metric` (then also `metric`, such as `cyclomatic`); `match` is a regular expression on the
name. An `unsupported` row means a language has no such facts (Go has no identifiers,
metrics, annotations or impls): say so, never guess.

## 4. Probe (T1)

| Claim kind | Body | Support counts |
|---|---|---|
| `graph` | `roles` (each `{name, select}`) and one `constraint` in `.zoner/architecture.yaml` syntax (`forbid`, `allow_only`, `layers`, `acyclic`, `independent`, `protected`, `require_via`, `purity`, `port_has_impl`) | the imports (or ports) it governs that conform |
| `selector` | `select` (one selector) and `expect`: `only_in`, `none_in`, `count_min` or `count_max` | the matched files that meet it |
| `metric` | `metric`, `max` and optionally `files` (one selector) | the functions at or under `max` |
| `rule` | `yaml` (one rule envelope of kind `syntax`, `extract` or `metric`) and `sample` (default `true`: 200 seeded files of its scope) | the files without a finding; a sampled verdict is at most `look_closer` |

```json
{"action": "probe", "scope": "<module>", "claims": [{"id": "c1-domain-pure", "statement": "domain imports nothing from adapters", "kind": "graph", "roles": [{"name": "domain", "select": ["path:<root>/src/domain/**"]}, {"name": "adapters", "select": ["path:<root>/src/adapters/**"]}], "constraint": {"forbid": {"from": "domain", "to": "adapters"}}}]}
```

A `graph` claim defines the roles it names; with a committed architecture it may omit
`roles` and name the committed ones.

### Constraint syntax

One primitive per list item, with its parameters; `id:`, `message:` and `fix:` (the fix
instruction its findings show) sit next to it. Wherever a role goes, a role list or a
selector may stand directly: `path:<glob>`, `name:<regex>`, `ext:<package>` (`ext:*`: any
third-party package; a path below a package names that part alone: `ext:lodash/fp`,
`ext:requests.adapters`, `ext:k8s.io/utils/pointer`), `std:<module>`. A package pattern that matches no imported package
checks nothing: probe and verify warn, with a fix when one is clear (Go:
[wiring-go.md](wiring-go.md)). A cross-cutting dimension (browser/node, a platform) needs
no role. Optional keys: `forbid.except`, `layers.closed`, `acyclic.include_type_only`,
`include_mod_decls` (`acyclic`, `independent`), `port_has_impl.require_fake`.

```yaml
schema: 1
roles:
  - {name: ui, select: ["path:ui/**"]}
  - {name: app, select: ["path:app/**"]}
  - {name: domain, select: ["path:domain/**"]}
  - {name: port.out, select: ["path:ports/**"]}
  - {name: adapter.out, select: ["path:adapters/**"]}
  - {name: shared, select: ["path:shared/**"]}
constraints:
  - forbid: {from: domain, to: [adapter.out, "ext:axios"]}
  - allow_only: {from: domain, to: [domain, shared]}
  - layers: {order: [[ui], [app], [domain]], mode: strict}  # relaxed: any lower layer
  - acyclic: {scope: "path:**", granularity: module}  # or file, package
  - independent: {members: "path:src/features/*"}
  - protected: {target: "path:src/features/*", only_via: public_api}
  - require_via: {from: ui, to: adapter.out, via: app}
  - port_has_impl: {port_role: port.out, impl_role: adapter.out, min: 1}
  - purity: {role: domain, forbid_external: ["ext:*", "std:fs"]}
  - id: arch/node-not-browser
    forbid: {from: "path:src/node/**", to: "path:src/browser/**"}
    fix: Move the shared code to src/common/.
```

### Role names carry meaning

Built-in code rules read a role's kind from its name: driven ports `port.out` (or
`ports.driven`) and adapters `adapter.out`; driving `port.in`, `adapter.in`;
`infrastructure` is a driven adapter; `bootstrap`, `main`, `composition_root` are
composition roots; `cli`, `bin`, `scripts`, `bench`, `examples` are entry points; `test`
is test code. `port_has_impl` makes its `port_role` a driven port and `impl_role` a driven
adapter. A bare `port` or `adapter` has no direction (verify warns):

- without a driven-port role, `perf/port-call-in-loop` (N+1 calls) is inactive and
  `perf/await-in-loop` no longer yields to it;
- `agent/debug-leftover` and `error/unwrap-in-lib` exempt entry points, composition roots
  and tests, `error/broad-catch` the first two; `design/fan-out` and
  `design/shallow-passthrough` exempt composition roots (and driving adapters);
  `complexity/params` exempts adapter constructors.

Use this vocabulary when it fits; other names suit roles no such rule needs.

Modules with their own layers use the partition form; `preset: none` adds no rule of its
own (`depends_on` is documentation only; enforce one with a `forbid` on `path:` selectors),
and each layer's selectors are repository-relative:

```yaml
schema: 1
partition:
  preset: none
  modules:
    - {name: api, select: ["path:api/**"]}
    - {name: worker, select: ["path:worker/**"], depends_on: [api]}
layers:
  api:
    preset: none
    roles:
      - {name: domain, select: ["path:api/domain/**"]}
      - {name: http, select: ["path:api/http/**"]}
    constraints:
      - forbid: {from: domain, to: http}
      - forbid: {from: "path:api/**", to: "path:worker/**"}
  worker: {preset: none}
```

## 5. Verdicts

Zoner's bands are calibration targets; never recompute them.

| Verdict | When | What you do |
|---|---|---|
| `keep` | at least 30 sites and at least 95% conform | Put it in the proposal; its counterexamples become debt (or `intended`, with evidence) |
| `refine` | 80% to 95% conform, one class holds at least 80% of the violations | Narrow the scope, propose an exception for that class, or fix the selectors; probe again |
| `look_closer` | 80% to 95% conform, violations spread over several classes | T3: read only its class samples, then refine or drop it |
| `drop` | under 80% conform | Drop it: the code does not work that way |
| `too_few` | under 30 sites | Ask the user only if it matters; otherwise drop it |
| `vacuous` | no site at all | Its selectors match nothing: fix them or drop it |

Each result has `support`, `violations`, `total`, `confidence_permille` and up to 8
counterexample `classes` (directories, roles or package, a count, 3 samples). Quote them.

A sample `a.ts:7 y.ts via index.ts` imports the barrel `index.ts`, which re-exports `y.ts`:
`forbid`, `layers` and `independent` see through barrels, `allow_only` and `protected` judge
the direct hop. For "only through the facade", `require_via` or `allow_only` the facade role.

## 6. The ledger

Every capture response carries the session's `ledger`: each claim probed, its latest
verdict and counts, and a `revision` that grows when the same id is probed with another
body. On resume read it first; probe `stale: true` entries again (the code changed); never
re-probe an unchanged claim hoping for another verdict.

## 7. Stop rules

Stop exploring a module, and summarise it for the user, when every verdict is `keep` or
`drop` (an unasked `too_few` or `vacuous` counts as dropped), when
two consecutive `probe` rounds changed no verdict in the ledger, or when its budget is spent:
**4 `probe` calls and 12 sample files read**.

## 8. From kept claims to a proposal

Kept graph claims become the architecture, each constraint with an explicit `id:` that a
claim names ([dossier.md](dossier.md)); their counterexamples are dispositioned as in
[dispositions.md](dispositions.md): doubt means debt.
