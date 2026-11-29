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
| Every third-party crate is on the reviewed list of the crate that uses it. The domain may use `serde` and nothing else; the ports, the application and `sapiens-core` use none; the JSON adapter and the replay adapter use `serde` and `serde_json`; `adapter-windows` uses `windows`; `sapiens-windows` uses the five crates it seals with. A crate with no list may use none. | Architecture test |
| A crate the test does not know fails it. A driven adapter is named `adapter-<what it reads>`: an operating system, or `replay` for recorded sessions. | Architecture test |
| The domain uses no JSON library. | Architecture test |
| The domain, ports and application do not read files, processes, the environment or the network. | Architecture test, partly: see below |
| An adapter reports facts and holds no verdict logic: no thresholds, no lists of known names. | Review |
| On macOS, views show what they are given and read nothing; `System/` reads the Mac and translates it into the facts the core asks for, with no judgement about what they mean. | Review. `scripts/check.sh` checks that views import SwiftUI only, and that they name no AppKit, Accessibility or Core Graphics type (its geometry aside) and no type declared in `System/`, `Storage/` or `Observing/Collectors/`. `UI/CompanyLogo.swift` may name `NSImage`, because SwiftUI makes no image from data on macOS 15 |
| On macOS, `Wording/` imports Foundation and nothing else, so its words can be tested without the interface or the Mac. | `scripts/check.sh` |
| On macOS, every colour, typeface, size, corner and the glass live in `UI/Design/`, with values from the design guideline (`notes/design.html`). No other view writes a colour, a system font or a numeric corner. `site/assets/sapiens.css` is the web copy of the same guideline, kept by hand. | `scripts/check.sh` |
| On macOS, asking whether the app runs on macOS 26 is done in one place, the glass (`UI/Design/WindowGlass.swift`), and nowhere else. | `scripts/check.sh` |
| On macOS, what the app says uses the product's words: invitation, session, getting ready, rehearsal, finding, not covered. No text in `App/`, `UI/` or `Wording/` says dashboard, clock, tracking, suspicious, warning, verified, cheating, score or breach. | `scripts/check.sh`, on the app's string literals |
| On macOS, reading a report as the interviewer, the one development tool in the app, is inside `#if DEBUG`, so a Release build does not contain it. | `scripts/check.sh`, on the names and words of the tool |
| On macOS, a Release build has no default for the site's address and is refused without the https address of the published site, because the address goes into the mail that carries a report. | `scripts/check-site-address.sh`, as a build phase, and `scripts/check.sh`, which tries it on addresses it must refuse and holds `project.yml` to setting the address for Debug only |
| The Mac app takes no third-party dependencies. | Review |

Because each layer is its own crate, the dependency rules are not a lint that can be silenced: a crate cannot use what its manifest does not list.

What the architecture test does, exactly:

- It reads each crate's dependencies from `cargo metadata` and compares them with a list of what that crate may depend on. Dependencies used only by tests are not checked, so a test may use the replay adapter from any layer.
- It checks every non-test dependency that is not ours against the reviewed third-party list of the crate that has it, so an inner crate cannot take an operating-system crate or a cryptography crate, and a new crate starts with none.
- It scans the sources of the three inner crates for `std::fs`, `std::process`, `std::env`, `std::net`, `std::os`, `std::io` and grouped `std::{…}` imports. This catches the obvious ways of reaching the machine, not every way: it would not notice a clock read through `std::time`, for instance.
- It reads the root `Cargo.toml` and fails unless both profiles say `panic = "unwind"`. The C interface turns a failure inside the rules into an error reply, which only works when panics unwind; the setting is the default, so without the test it would look redundant and could be removed.

These tests hold what crosses a boundary:

| Test | Holds |
|---|---|
| [C header test](../core/crates/sapiens-core/tests/c_header.rs) | `sapiens_core.h` declares exactly the functions the library exports, each with as many parameters. It does not compare parameter types. |
| [Formats page test](../core/crates/sapiens-core/tests/formats_page.rs) | The JSON examples in [Formats](formats.md) are, value for value, the two files in `core/fixtures/formats/` that the Rust and site tests read. |
| Listed services ([core](../core/crates/sapiens-domain/src/listed_ai_tools.rs), [site](../site/tests/service-marks.test.js)) | `core/fixtures/formats/listed-ai-services.json` is every service the core lists, once, in its order. Every service the site shows by a mark is on it, and each of the ten providers chosen has its mark unless its owner requires a licence. |
| Shared format cases ([core](../core/crates/sapiens-domain/tests/formats.rs), [site](../site/tests/shared-formats.test.js), [app](../apps/macos/Tests/IconFormatTests.swift)) | The core and the site accept and refuse the same invitations and reports, and place every finding in the policy table the same way. The app's test takes the two cases at the icon's limit: the largest icon the app sends is the largest those cases accept, and the core takes it in an origin and refuses one byte more. |
| Sealed report cases ([site](../site/tests/sealed-report.test.js), [app](../apps/macos/Tests/SealedReportTests.swift)) | The site opens or refuses every case in `core/fixtures/formats/sealed-report-cases.json` as the case says, for the reason it gives, and opens the report CryptoKit sealed in `sealed-report-by-cryptokit.json`. It also refuses the sealed report with one byte changed, at every place of its clear part, the start of the report and its end, and at every 61st place between, and holds that a report with a finding, one without and one under an edited invitation all seal to the same length. The app's test opens and refuses the same cases with an opener that only the tests have, and opens what the app seals. |
| The app seals, the site opens ([sealing](../scripts/seal-with-the-app/main.swift), [opening](../scripts/open-what-the-app-sealed.mjs)) | `scripts/check.sh` compiles the app's own sealing code, seals `report.json` under `invitation.json`, and gives the bytes to the site's code, which reads them as the report page reads a file, opens them to the report as specified, and refuses them with no key and with one byte changed in each of about a thousand places. |
| The thresholds page ([check](../scripts/check-thresholds-page.sh)) | Each row of "The numbers, in one place" in [How it works](how-it-works.md#the-numbers-in-one-place) says the value of the constant the rules hold for it. A constant that is renamed or removed fails the check too, so the row is looked at again. |
| Shared wording ([core](../core/crates/sapiens-core/tests/scenarios.rs), [site](../site/tests/report-readings.test.js), [app](../apps/macos/Tests/WordingFixturesTests.swift)) | `core/fixtures/wording/` holds the words more than one of the site, the Mac app and the Windows host say, read at one locale and time zone: the invitation's words and durations, which the app says too, the reading of reports and of evidence, which only the site says now, and in `report-sending.json` what a candidate is told once the session has ended and the mail that carries the report, which the Mac app and the Windows host both say and [each](../apps/windows/tests/session.rs) is held to: how it ended, who can open the report, how to send it by hand, the name of the saved file, the mail's subject and body, and the title put on one line. The one sentence only Windows says, the mail of a host built without the address of the report page, is an entry of its own there. A duration there is also how the core writes one. Each report read there is the one a scenario gives: the core test fails when a change to the rules leaves it stale. |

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

Three kinds of comment are allowed. Every other comment is not.

1. **The licence identifier.** Every source file carries the line `SPDX-License-Identifier: AGPL-3.0-only` in the comment syntax of its language, for example `// SPDX-License-Identifier: AGPL-3.0-only`, and nothing else on that line. The source files are the Rust, Swift and JavaScript files, the C header, the stylesheet, the pages of the site, the shell scripts, and the files that configure a build in YAML or as an `.xcconfig` (`apps/macos/project.yml`, `.github/workflows/pages.yml`, `apps/macos/Config/Signing.xcconfig`). It is the first line of the file; in a shell script it is the second, directly after the shebang, and in a page of the site it is the second, directly after the doctype. What is not a source file carries no licence line: a `Cargo.toml` states the licence in its `license` field, and `.gitignore`, JSON, property lists, entitlements, images and the documents in `docs/` and `notes/` state none.
2. **Comments about proprietary intellectual property.** Their wording and rules are to be defined by the maintainers.
3. **What a tool requires in order to work or to pass the checks.** In this repository today, that is exactly:
   - the `# Safety` section the Rust linter requires on every public `unsafe` function, and the `# Errors` section it requires on every public function that returns a `Result`. Each holds what the linter asks for and nothing more;
   - the shebang line of a shell script (`#!/bin/sh`), and shellcheck directives (`# shellcheck disable=…`), with no reason written after one;
   - the preprocessor lines of the C header (`#ifndef`, `#define`, `#include`, `#ifdef`, `#endif`), and the `#include?` line of an `.xcconfig` file. These are directives and not comments; they are listed so that nobody removes one as a comment.

Nothing else: no explanatory comments, no documentation comments (`///`, `//!`, `/** */`), no section dividers (`// MARK:` included), no commented-out code, no TODO or FIXME notes. A `Cargo.toml` and `.gitignore` carry no comment at all.

One kind of file is left as it is: a mark in `site/assets/service-marks/` is kept as its owner publishes it, with whatever comment it came with, because an owner's terms can ask for the file unmodified.

**Enforced by `scripts/check-comments.sh`**, which `scripts/check.sh` runs first, over every file git tracks or would track, outside `.claude/`, `.zoner/`, `notes/` and the marks. It refuses a source file whose licence line is missing, is on another line or has more on it, and every comment that is not one of the kinds above, at the start of a line or after code. It reads the text literals of Rust, Swift and JavaScript, so that `//` inside an address or a regular expression is not taken for a comment, and in Rust it lets through a `# Errors` or `# Safety` heading and the lines directly under it. Before it reads the tree, `scripts/try-the-comment-check.sh` holds it to samples of each kind of file that it must accept and must refuse. Two things are left to review: that a required section says nothing more than the linter asks, and the two pages in `notes/`, which are working documents. When the maintainers define the comments about intellectual property, the script has to learn them.

What a comment would have said goes where it cannot drift from the code:

- **A name.** A value's name carries its unit and meaning (`secondsBetweenAutosaves`, not `interval`); a function is named for what it does; a boolean reads as a statement.
- **Structure.** A step that needed a heading becomes a function; a group of members that needed a divider becomes an extension or a type; a flag or a magic value becomes an enum or a named constant.
- **A test.** A behaviour that must not be simplified away is pinned by a test whose name states it.
- **`docs/`.** A design explanation that no name can carry is written in the page a reader would look in, where it can be read without opening the code. Work that is still to be done goes in the issue tracker.

## Code

**Rust**

- `cargo fmt` with the repository's `rustfmt.toml`; `cargo clippy` with pedantic lints and warnings as errors. The lints that are allowed are listed in the root `Cargo.toml`. Two of them need their reason said: the two cast lints (`cast_possible_truncation`, `cast_precision_loss`) are allowed because evidence text is built from many small counts, and those casts are bounded by the sizes of the windows the rules look back over; `struct_excessive_bools` is allowed because the records that cross the boundary are plain facts about a window, an app or a machine. Enforced by `scripts/check.sh`.
- `unsafe` appears only in `sapiens-ffi` and `sapiens-core`, the two crates that speak the C interface, and in an operating-system adapter where it calls the system. Compiler: `sapiens-domain`, `sapiens-ports`, `sapiens-application`, `adapter-replay` and both roots of the Windows host (`apps/windows/src/lib.rs` and `main.rs`) carry `#![forbid(unsafe_code)]`. An operating-system adapter is the one other place: `adapter-windows` does not carry the attribute, because it calls the system with `unsafe`, and keeps every such call in `src/win32/` ([Porting to Windows](porting-to-windows.md#what-was-decided-and-may-be-wrong) says what was decided). That folder is held by review.
- No `unwrap`, `expect` or `todo!` outside tests. A function that cannot fail has no way to; one that can returns a `Result` or an honest default. Review.
- Counts that come from a host are added with saturating arithmetic. A host can send anything. Tests.
- A tuning number is a named constant at the top of the file that uses it.

**Swift**

- The types in `Core/CoreTypes.swift` mirror the core's JSON field for field, under the core's names. The one exception is the core's `Environment`, which is `MachineEnvironment` in Swift because SwiftUI already has an `Environment`. Change them together with the Rust types, in one change. The core refuses fields it does not know, which catches a renamed field; a field added on the Rust side is not caught and has to be added in Swift by hand.

**Naming**

- A boolean reads as a statement: `is_`, `has_` or `can_` in Rust, `is`, `has` or `can` in Swift. A trait the rules derive about an app may instead be a verb in the third person (`uses_ai`, `listens`, `reacts`), which reads as a statement too.
- A limit is named by a plain superlative and what it bounds, with its unit, in all three languages: `MOST_` and `FEWEST_` for a count (`MOST_ICON_BYTES`, `mostProcessesListed`), `LONGEST_` and `SHORTEST_` for a length (`SHORTEST_USABLE_SIDE_POINTS`), `LEAST_` for a share or a ratio (`LEAST_ACTIVE_SHARE_AFTER_INPUT`). Never `MAX`, `MIN`, `MAXIMUM` or `MINIMUM`, so that a search for the superlatives finds every limit.
- One concept has one name, in Rust, in Swift, in JavaScript and on the wire. A wire name is the camelCase form of the Rust field, written by the `rename_all` attribute and never by a rename of one field.
- An app and a program are two things. An app is what the report gives a row to: everything that ran under one name (`apps`, `cpuByApp`). A program is one executable file, and an app can have several (`ProgramName`, `program.rs`, `split-across-programs.json`). Neither word stands in for the other.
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

- **Some readings of the Mac live outside `System/`** on macOS. [Architecture](architecture.md#where-the-macos-app-does-not-match-this-yet) lists them.
- **Some names still cover several things.** "Session" is the session a candidate runs, the object a host holds for it, and the part of the report that says when it ran; "verdict" is used in these pages and in the descriptions of scenarios for what the rules conclude about an app, which in the code, in its tests and in the names of fixtures is evidence and a finding, where evidence is what the rules say about an app in a second and the lines that support a finding, and never that an app did something, which is activity; "host" is the program that links the core. Where a connection goes is a destination, never a host.
- **What the machine could not read has two names.** The product, the wire and the report say "not covered" (`notCovered`); the type of one entry and the modules that derive them say blind spot (`BlindSpot`, `blind_spot.rs`, `judge/blind_spots.rs`). A search for either finds about half the code.
- **Several files hold more than one thing, and a few are named for something they do not declare**: `UI/Design/Typeface.swift` declares `TextStyle`, `UI/Design/Metrics.swift` six enums of sizes, and `Core/ExpressibleInJSON.swift` two extensions.
