# Code review

How this repository is reviewed. A review here is adversarial and has five axes. Each axis is looked at by one reviewer, and every finding is then challenged by a second reviewer whose job is to refute it. Only findings that survive are acted on.

This page is the single description of the review. People follow it by hand; agents follow it through the saved workflow described below, whose reviewers are told to read this page.

## When to run one

- After a wave of changes, before it is committed or merged.
- Before a release.
- When something in the code looks out of place and you want to know whether it is one case or a pattern.

## How to run it

In Claude Code, the review is a saved multi-agent workflow, kept in this repository at `.claude/workflows/five-axis-review.js`. It needs multi-agent orchestration, so ask for it in those words:

```
ultracode: run the five-axis-review workflow
```

To review only part of the tree, name the paths:

```
ultracode: run the five-axis-review workflow on core/crates/sapiens-domain and apps/macos/Sapiens/Core
```

It runs ten agents: five reviewers, one per axis, each followed by a challenger. It changes no file. It returns the confirmed findings, the refuted ones with the reason, and anything the challenger noticed that the reviewer missed.

Without Claude Code, do the same by hand: one person per axis, and a second person who tries to disprove each finding against the code.

## Rules for every reviewer

- **Read-only.** A review changes nothing. No edits, no formatting, no builds that write into the tree. Scratch work goes outside the repository.
- **Read the code, not the file names.** Every finding cites a file and line that was actually read.
- **Judge the code against what the project says about itself:** [architecture](architecture.md), [conventions](conventions.md), [formats](formats.md). Where the code and those pages disagree, that is a finding, and say which one is wrong.
- **Verify before reporting.** A claim that something is unused, or only used by one caller, is checked with a search first.
- **No taste without a cost.** A finding says what goes wrong, or will go wrong, because of it.
- **No padding.** If the code is clean on a point, say so and move on.
- **Out of scope:** generated and vendored material (`target/`, `build/`, `*.xcodeproj`, `Cargo.lock`, `LICENSE`, `.claude/`, `.mcp.json`), and anything about how software could avoid being noticed by Sapiens.

## The five axes

### 1. DRY

*Is any piece of knowledge written in more than one place?*

Look for the same rule, threshold, wording, list or algorithm appearing twice: within one language, or once in Rust and once in Swift or JavaScript. Look for parallel code paths that do the same job, types that mirror each other by hand, constants repeated as literals, near-identical functions, copied test helpers, and documentation that restates a number the code also holds.

For each one, say where every copy is, what breaks when one changes without the other, and the single place the knowledge should live. Mirrored types across a language boundary are sometimes unavoidable: say whether something mechanical already catches drift, and whether it is enough.

Do not report two things that merely look alike but would change for different reasons.

### 2. Scope

*Is this scope well set up? Does it hold only what belongs to it, with nothing that is really used by, or already clearly owned by, something else?*

Ask it of every type, function, module and file. Look for:

- a type carrying properties that only another function or type uses, or that duplicate something identified elsewhere;
- state held somewhere wider or longer-lived than it needs to be;
- parameters that are unused, or passed through only to reach something else;
- a function or type doing two jobs;
- a file or module that owns things belonging to a different one;
- visibility wider than needed;
- a type reaching into another's internals instead of asking it;
- dead code.

For each one, name the item, say what does not belong in it and where that should live instead.

An example of the kind of thing this axis exists to catch: the rules holding the session's invitation, when the invitation belongs to the session that uses the rules.

### 3. Naming

*Are names consistent, and are the conventions themselves good?*

First work out the conventions the code actually follows, per language: booleans, types for the same concept across Rust, Swift, JavaScript and the JSON formats, files and folders, tests, constants, and the vocabulary of the domain. Then report:

- names that break the convention the rest of the code follows;
- one concept under two names, or two concepts under one;
- names that mislead about what a thing is or does;
- names left over from earlier versions of the product;
- names that describe how something is built instead of what it means;
- vague names where a precise one exists;
- file names that do not match what the file holds;
- test names that do not state the behaviour;
- a convention that is followed consistently and should not be.

Give the current name with its location, what is wrong, and the name to use instead. Group sibling renames into one finding.

### 4. Architecture

*Does this import, export and refer to things correctly, according to the architectural decisions of this code base?*

The architecture is hexagonal, and [architecture](architecture.md) says who may depend on whom: the domain on nothing of ours, ports on the domain, the application on ports and domain, adapters on ports and domain and never on the application or each other, composition roots on everything. On macOS: views show what they are given and read nothing, and the code that reads the Mac decides nothing.

Read the architecture test to see what is enforced, then look for what it does not catch:

- a reference that goes the wrong way, including between folders of a single module, where imports cannot show it;
- layering honoured in the dependency list and broken in spirit: rules or thresholds outside the domain, domain types shaped by one adapter's needs, application logic sitting in an adapter or a composition root;
- a rule stated in the documentation that nothing enforces;
- a crate or module whose public surface is wider than its role needs;
- a place where the architecture itself is unclear.

For each one give the file and line, the rule it breaks and where that rule is stated, the correct direction, and the fix. Keep three kinds apart: a violation of a stated rule, a rule with no enforcement, and an unclear architecture.

### 5. Comments

*Does the code explain itself, with no comments other than the kinds the conventions allow?*

[Conventions](conventions.md#comments) lists the only comments allowed: the licence line, notices about proprietary intellectual property, and what a tool requires. Everything else is a finding. Report:

- comments that are not one of the allowed kinds, grouped by file;
- places where removing a comment would lose information, with the rename, extraction, restructuring or test that would let the code carry it instead;
- code that has no comment and still cannot be understood without one: a magic value, a name that says nothing, a step with no stated reason;
- comments a tool depends on, so that removing them changes behaviour or fails a check;
- design explanations that live only in comments and belong in the documentation.

Give counts per language and per top-level folder, so the size of the job is clear.

## The challenge

Each axis has a second reviewer who receives the first one's findings and tries to refute every one. A finding stands only if the challenger confirms from the code that it is factually correct and that acting on it would improve the code. It is rejected if it is wrong, if it misreads the code, if it describes something intended and documented, if it is taste with no cost, or if the proposed fix would make things worse. If the challenger is not sure, the finding does not stand.

The challenger also names anything important on that axis that the first reviewer overlooked.

## What a finding contains

| Part | Content |
|---|---|
| Severity | High, medium or low |
| Location | Files and lines |
| Title | The problem, in one sentence |
| Detail | What exactly is wrong, with the evidence read |
| Fix | The concrete change recommended |
| Challenge | What the second reviewer read that confirms it, and any correction to the fix |

## After the review

- Confirmed findings are fixed, most severe first. A fix that changes behaviour comes with a test.
- Where a finding shows the documentation is wrong, the documentation is fixed in the same change.
- Where the same problem keeps coming back, add a check for it to the architecture test or to `scripts/check.sh`, and a line to [conventions](conventions.md).
- After a large round of fixes, run the review again. A fix is new code.
