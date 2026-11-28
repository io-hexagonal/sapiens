# Routing hint: greenfield

The module has no source files yet (`empty`), or the repository has no commits. Choose an
architecture before the first line of code (nothing to baseline or probe): a preset or
`custom` roles with a `layout`; the user's correction wins.

## 1. Ask at most 3 questions, in message (A)

Ask only what you cannot read from the repository:

1. What will it be: a service or API, a CLI, a library, a UI app, or a worker?
2. Which language and framework? Zoner checks TypeScript/JavaScript, Python, Rust and Go.
3. How will it grow: a small tool, or a larger domain with several integrations or teams?

## 2. Read the catalog

Call `zoner_capture` with the module's language:

```json
{"action": "catalog", "language": "<language>"}
```

Each preset comes with `fits_when` (when it is a good choice) and the `layout` for that
language: the folders a new module starts with and the role of each. The same data is in
[presets.md](presets.md).

## 3. Recommend one and a runner-up, then let the user pick

Match the answers to `fits_when` (a service with several integrations fits hexagonal; a
small CRUD API layered; a React app by feature feature-sliced). Present the
recommendation, a runner-up and "other"; the user picks. Record the choice as a decision
whose `id` is the approval item `preset:<module path>` (`preset:cli`).

When the team wants a structure no preset has (it has a design doc, or another module of
the repository shows the pattern), use `custom: true` with a `layout`: each planned role
and its directory ([dossier.md](dossier.md)), the roles and constraints in
`architecture_yaml`, and a claim with evidence for each constraint.

## 4. Verify

Send the module with `persona: "greenfield"`, the chosen `preset` (or `custom: true` and
its `layout`) and the required `language` (no files to infer it from). Send no `goal`
(nothing to migrate; Zoner rejects one). The report lists the planned roles; empty roles
are allowed in an empty module.

## 5. Accept, then scaffold with your own tools

After `accepted`, the response has `scaffold`: `[{dir, role, hint, file}]`, from the
preset's or your `layout`. Each `hint` ends with the language's wiring (`package domain`
in `internal/domain/doc.go`; `pub mod domain;` in `src/lib.rs`; `__init__.py`;
`index.ts`); `file`, when set, is the stem the folder needs (`main` is `main.go`). A
module with a composition root (a root `main.go`) gets no second one. Ask before creating anything, for example "Create these 6 folders with a stub
file each?". On yes:

- create each folder with one stub file, following the language notes:
  [TypeScript/JavaScript](wiring-ts.md), [Python](wiring-python.md),
  [Rust](wiring-rust.md), [Go](wiring-go.md) (the package files they ask for, such as
  `__init__.py` or `src/lib.rs`, are mapped to `bootstrap`, never unmapped);
- keep the stubs empty of logic: a doc comment that says what belongs in the folder (the
  `hint`) is enough;
- run `zoner_check` and fix anything it reports before writing real code.

Zoner never writes outside `.zoner/`: the scaffold is yours to create, and the user's to
refuse.
