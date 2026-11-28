# Migrating existing code, one seam at a time

With **"Migrate the existing code"** (`goal: migrate`), acceptance is as for "new code
only" (every existing violation baselined, `zoner_check` clean at once, new code enforced),
and `.zoner/capture.json` also records a **migration plan**: the target preset, the initial
debt and the ordered **seams**. A seam is one counterexample class (`class_id`, from role,
to role, count, sample files), ordered innermost source role first (domain, application,
adapters: outer code depends on inner), then larger count, then class id, per module.

Zoner never edits source. You make each change with your own tools, after the user
approves it, and the CLI `zoner check` shrinks the baseline as violations disappear.

## Starting or resuming

Right after acceptance, offer to start: "Shall I start migrating `worker/` to layered,
one step at a time?" Start only on yes.

To resume ("continue the zoner migration", or work on architecture debt), call
`zoner_capture` with `{"action": "plan"}`: the accepted plan with each seam's **live**
remaining count and the total remaining against the initial debt. Each seam reads as its
directories and roles (`src/utils → src/db (shared → persistence)`). A seam with nothing
left and nothing new is done. With no accepted plan it says so: offer the capture flow
(SKILL.md) instead, or update mode to switch a module's `goal` to `migrate`.

`plan` refuses to report progress it cannot measure, and its NEXT line says what to do:

- **`baseline.json is missing`**: every finding looks new and no debt looks fixed.
  Restore `.zoner/baseline.json` from git; never re-create it to make numbers move.
- **`architecture.yaml differs from the accepted capture`**: it was edited after the
  capture, so the counts measure another target and no seam is done. Restore it from git,
  or re-capture in update mode for a new plan.
- **`the target <preset> checks nothing in <module>`**: it maps none of the module's
  files, so 0 debt is not a finished migration. Ask the user for another target (update
  mode).

## The loop

One seam per step. Ask before each step. For the first seam that is not done:

1. **Explain** the step: which files move, which interface is extracted or which import
   is inverted, and why that removes the seam's violations. Quote Zoner's count and the
   sample files; read the files before you explain.
2. **Ask** the user. "Skip this seam" and "stop for now" are always options.
3. **Apply** the change with your own tools, the smallest one that removes the seam.
   Keep behaviour unchanged: a migration step is a refactor.
4. **Run the project's tests** (and its build or type check). If they fail, fix the
   step or revert it and tell the user; never leave the code broken.
5. **Run `zoner check` in the shell** with the `zoner` server's launcher from `.mcp.json`
   or `.codex/config.toml` (`npx -y zoner@<version> check` under npx; `plan`'s NEXT line
   names it). It fails on new findings and drops fixed violations from
   `.zoner/baseline.json`, so the smaller baseline lands in the step's commit;
   `zoner_check` over MCP does not shrink it. New findings mean the step moved the problem
   (a moved file keeps its violation as new code): fix them before going on.
6. **Report progress**: call `{"action": "plan"}` and quote it ("debt 41 → 33; 4 of 9
   seams done"). A file moved without removing its import shows as `new` on its seam and
   module, and its debt does not drop: if `new` is not 0, say so and fix those first.
   Suggest committing the step (code and `.zoner/` together) before the next.

Then ask whether to continue with the next seam. Never batch-migrate silently: one
approved, reviewable, commit-sized step at a time. Never edit `.zoner/` to make progress
look faster; only fixed code lowers the counts.

## When a seam resists

- The fix needs a design decision (where an interface belongs, which module owns a
  type): ask the user, with the options and their cost.
- The seam is really intended (documented) or a mapping mistake: stop migrating it and
  offer update mode to disposition it again with evidence. Do not work around the target.
- A count went up in `plan`: new code added violations (new findings in `zoner_check`).
  Fix those first.
