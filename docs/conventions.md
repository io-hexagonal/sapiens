# Conventions

The rules contributions are held to. Each one says how it is enforced: by the compiler, by a test, by a script, or only by review. Where the code does not yet follow a rule, [the last section](#where-the-code-does-not-follow-these-yet) says so.

## Architecture rules

| Rule | Enforced by |
|---|---|
| The domain depends on nothing of ours. | [Architecture test](../core/crates/sapiens-core/tests/architecture.rs) |
| Ports depend on the domain only. | Architecture test |
| The application depends on the ports and the domain, never on an adapter. | Architecture test |
| An adapter depends on the ports and the domain, never on the application or another adapter. | Architecture test |
| Only a composition root (`sapiens-core`, `sapiens-windows`) may know both the application and an adapter. | Architecture test |
| Every third-party crate is on a reviewed list. | Architecture test |
| A crate the test does not know fails it. A driven adapter is named `adapter-<what it reads>`: an operating system, or `replay` for recorded sessions. | Architecture test |
| The domain uses no JSON library. | Architecture test |
| The domain, ports and application do not read files, processes, the environment or the network. | Architecture test, partly: see below |
| An adapter reports facts and holds no verdict logic: no thresholds, no lists of suspicious names. | Review |
| On macOS, views show what they are given and read nothing; `System/` reads the Mac and translates it into the facts the core asks for, with no judgement about what they mean. | Review. `scripts/check.sh` checks only that views import interface frameworks and nothing else |

Because each layer is its own crate, the dependency rules are not a lint that can be silenced: a crate cannot use what its manifest does not list.

What the architecture test does, exactly:

- It reads each crate's dependencies from `cargo metadata` and compares them with a list of what that crate may depend on. Dependencies used only by tests are not checked, so a test may use the replay adapter from any layer.
- It checks every non-test dependency that is not ours against the reviewed third-party list.
- It scans the sources of the three inner crates for `std::fs`, `std::process`, `std::env`, `std::net`, `std::os`, `std::io` and grouped `std::{…}` imports. This catches the obvious ways of reaching the machine, not every way: it would not notice a clock read through `std::time`, for instance.

## zoner

zoner is the architecture linter this project uses on top of the test above. `scripts/check.sh` runs `zoner check` when zoner is installed.

zoner needs an architecture description under `.zoner/`, and by its own design a person has to accept that description at a terminal; tools and agents may not write it. Until a maintainer has done that, zoner runs its general rules only. When the architecture is captured, these are the roles to give it:

| zoner role | Paths |
|---|---|
| `domain` | `core/crates/sapiens-domain/src/**` |
| `port.in` | `core/crates/sapiens-ports/src/driving/**` |
| `port.out` | `core/crates/sapiens-ports/src/driven/**` |
| `application` | `core/crates/sapiens-application/src/**` |
| `adapter.in` | `core/crates/sapiens-ffi/src/**` |
| `adapter.out` | `core/crates/adapter-*/src/**` |
| `bootstrap` | `core/crates/sapiens-core/src/**`, `apps/windows/src/**` |

Preset: `hexagonal`. Adapters are independent of each other. No baseline: the code should start clean, with nothing grandfathered in.

## Comments

The code explains itself through its names and its structure. It is not explained in comments.

When something seems to need a comment, change the code until it does not: give the value a name that carries its unit and meaning, extract the step into a function named for what it does, make the state a type, or pin the behaviour with a test whose name states it.

Two kinds of comment remain:

- **The licence identifier** on the first line of every source file.
- **What a tool requires**: the safety sections the linter demands on `unsafe` functions, and directives that other tools read.

Design explanations belong in `docs/`, where they can be read without opening the code.

## Code

**Rust**

- `cargo fmt` with the repository's `rustfmt.toml`; `cargo clippy` with pedantic lints and warnings as errors. The lints that are allowed are listed in the root `Cargo.toml`. Enforced by `scripts/check.sh`.
- `unsafe` appears only in `sapiens-ffi` and `sapiens-core`. Review.
- No `unwrap`, `expect` or `todo!` outside tests. A function that cannot fail has no way to; one that can returns a `Result` or an honest default. Review.
- Counts that come from a host are added with saturating arithmetic. A host can send anything. Tests.
- A tuning number is a named constant at the top of the file that uses it.

**Swift**

- The types in `Core/CoreTypes.swift` mirror the core's JSON field for field. Change them together with the Rust types, in one change. The core refuses fields it does not know, which catches a renamed field; a field added on the Rust side is not caught and has to be added in Swift by hand.

**Naming**

- A boolean reads as a statement: `is_`, `has_` or `can_` in Rust, `is`, `has` or `can` in Swift.
- One concept has one name, in Rust, in Swift and on the wire.
- A file holds one thing and is named after it.
- A test is named as a sentence that states the behaviour: `a_call_app_with_a_hidden_toolbar_and_a_microphone_gets_privacy_flags_and_no_ai_finding`.

## Tests

- **Behaviour is specified by scenarios.** A change to a verdict starts with a [scenario](scenarios.md).
- **Each rule is tested next to the rule**, including its exact boundary (one below the threshold, and at it).
- **The optimised build is tested too**, because that is what ships.
- **Test strength is measured.** `cargo mutants --package sapiens-domain` changes the rules one operator at a time and counts how many changes the tests notice. A surviving mutant is a missing test.

## Wording of evidence

Evidence is read by people who may act on it, so its wording is part of the rules.

- State what was observed, in the past tense, with how long it lasted.
- Never state intent, and never use words that read as proof.
- Say what is not known. "No listed AI service was seen" is a fact; "it is not using AI" is not.
- An origin that could not be read says nothing either way.

## Fairness comes first

A wrong accusation is the worst failure. Any change that widens what is flagged must add scenarios for the honest setups nearest to it, and the review question is always "who does this wrongly flag?".

## Where the code does not follow these yet

These conventions describe where the code is going. It is not all there, and it is better to say so than to let the page mislead.

- **Comments.** The existing code was written before the no-comments rule and still carries explanatory comments throughout. They are being removed as the code is made to explain itself.
- **Views on macOS read the Mac in places**, and some readings of the Mac live outside `System/`. [Architecture](architecture.md#where-the-macos-app-does-not-match-this-yet) lists them.
- **Naming is not yet consistent.** Some concepts have two names (the place an app comes from is both "origin" and "provenance"), some names cover several things ("session", "verdict", "host"), a few booleans lack their prefix, and the macOS app still uses words from the session recorder it grew out of ("clock in").
- **Several files hold more than one thing.**
