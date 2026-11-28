# Reading the triage

`triage` is read-only and deterministic. Quote its values; do not recompute them.

## Repository fields

| Field | Meaning | What to do |
|---|---|---|
| `root`, `root_warning` | The directory Zoner serves. `root_warning` is set when it holds no `.git`, `.zoner/` or manifest but a directory above it does. | With a warning, ask the user whether the repository is the directory it names before capturing. |
| `committed` | `none`: no `.zoner/architecture.yaml`. `same`: one is current (the accepted capture's, or Zoner's draft from the code). `differs`: one is something else (edited since the capture, or hand-written). `incomplete`: `.zoner/capture.json` exists but its acceptance did not finish (architecture, baseline or conventions missing). | `none`: capture. `same` or `differs`: set up; offer update mode, enter it only if the user wants. `incomplete`: capture again in update mode. |
| `captured` | True when `.zoner/capture.json` is committed. | `differs` with `captured: false` is a hand-written architecture, or one from a preset initialisation. |
| `spec_hash` | The hash of the committed architecture. | Copy it into `base.spec_hash` in update mode; otherwise `null`. |
| `pending` | A capture staged in `.zoner/pending/` and waiting for the user: `stage_hash`, `proposal_hash`, `staged_by_client` and the `command` that accepts it. | Ask the user to run `command` in a terminal window in the root. Do not stage again unless they want changes. |
| `skill` | This project's zoner-architecture skill for this client: `status` (`current`, `stale`, `missing`) and the `refresh_command`. | `stale`: give the user `refresh_command`; they run it and restart the client. `missing` (a user-level install does not show here): mention `refresh_command` once and continue. |
| `scaffold` | For an accepted greenfield module: each planned directory (`module`, `dir`, `role`, `hint`, `file`) and whether it `exists`. | While none of a module's exists, offer to create them (ask first). Once the user has started some, leave the rest to them. |
| `files`, `test_files` | Analysed source and test files: what `zoner check` analyses. | |
| `unassigned` | Analysed files in no module that no committed role maps (`files`, top-level `dirs`): no rule checks them. | Mention them; often scripts or tooling. If most code is here, declare partitions. |
| `unsupported` | Source files of languages Zoner does not analyse (`files`, `languages`: java, ruby, …). | Zoner cannot check that code; say so. |
| `tests_only` | Test files of modules with no other code. | Nothing to map there. |
| `workflow` | `name`, `version` and `hash` of the workflow this Zoner ships. | Informational. |
| `history` | Whether the repository has commits. | `no_commits` with empty modules: a new project. |
| `repo_hints` | Declared-intent files outside every module (`path`, `kind`). | Read them first, like a module's `hints`. |

## Per-module fields

| Field | Meaning |
|---|---|
| `path` | The module's name (`.` for a single-module repository; `api`, `p01`, `apps_web` for packages). Use it as the dossier `path` and rank's `module`. |
| `root` | The module's directory, repo-relative (`packages/p01`; `.` for the repository). Accepted wherever a module is named, like `path`. |
| `languages`, `files` | What Zoner parsed there (non-test files). A module without files shows its manifest's language. |
| `shape` | `empty`: no code yet (a package with only its manifest is a module too; a config-only package is none). `code`: analysed code; what it follows is yours to establish. `unsupported`: only languages Zoner does not analyse (skip it; never greenfield). `tests_only`: only test files (skip it, or greenfield if the user starts code now). Test files never count in `files`. |
| `cross_dir_edges`, `one_way_permille`, `dir_cycles` | Imports between the module's directories, the share with no import back, and directory cycles. |
| `layout` | Per preset, `layout_files`: files its own selectors anchor. Where files sit, not what the code follows (`services`, `db` sit in tangled apps too): compare presets with `rank`. |
| `hints` | Declared-intent files found in the module (`path`, `kind`), at most 32 per list: `architecture_doc` (ARCHITECTURE.md, `docs/*architecture*.md`), `adr` (an ADR directory such as `docs/adr` or `docs/decisions`), `agent_instructions` (AGENTS.md, CLAUDE.md, `.cursorrules`, `.github/copilot-instructions.md`), `readme_architecture` (a README heading at `line`), and boundary-tool configs: `dependency_cruiser`, `import_linter` (`pyproject.toml`, `.importlinter`), `eslint_boundaries`, `biome_restricted_imports`, `import_restrictions`, `archunit`, `nx_tags` (`project.json` tags), `go_arch_lint`. Read them first; Zoner lists paths only. |

Zoner gives facts, never a verdict: the persona is your call. An ADR's "we use hexagonal"
is a claim to probe ([hypotheses.md](hypotheses.md)), not evidence.

## Monorepos and mixed repositories

Every directory with its own manifest (`package.json`, `pyproject.toml`, `go.mod`,
`Cargo.toml` below a repository without a root `Cargo.toml`, …) is one module, including
`apps/*` and new packages with only a manifest. A root that is a package too (`go.mod`,
workspace `package.json`, `pyproject.toml`) is one more module for its other code. Each module is planned on its own: one
module can be `established`, another `unstructured`, a third `greenfield`, all in one
message (A) and one dossier. A module of only tooling, generated or vendored code is a
good candidate for `skipped`; say why.

A dossier lists only the modules to check (the rest are `skipped`). A report too large
for one page continues: follow its cursors.

## Survey fields

`survey` is the second T0 call, per module (`scope`: its `path` or `root`) or for the
whole repository. Quote its numbers.

| Field | Meaning and use |
|---|---|
| `files`, `edges`, `languages`, `analysis_gaps`, `modules` | Non-test files in the scope, the imports between them, what Zoner could not see, the triage rows in it. |
| `structure` | `acyclic`, `sccs`; `layering_permille` (cross-group imports that point one way; high: probe `layers`); `cohesion_permille` (imports that stay in their group; low: try `groups` or `partitions`). |
| `groups`, `matrix` | The groups (directories, or your `groups` plus `(other)`) and, per importing pair, imports, files and kinds. Paged with `next_cursor`. |
| `empty_pairs` | Group pairs that never import each other: `forbid` or `independent` candidates. |
| `hotspots`, `cycles` | The most imported and importing files and groups; import cycles with a sample chain. |
| `externals` | External packages per group: one group alone is a `purity` candidate. |
| `vocabulary` | Per module and preset, files each role's selectors anchor: role names, never a ranking. |
| `candidates`, `mined` | Claims mined from the facts, with counts and a claim body to probe as is. |
| `ledger`, `cost` | The claims probed this session ([hypotheses.md](hypotheses.md)), and the work done. |
