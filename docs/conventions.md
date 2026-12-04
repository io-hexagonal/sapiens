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
| A host written in Rust takes from the JSON adapter its two documents (`sapiens_ffi::documents`) and nothing else: it does not drive a session through the C interface's functions. | Architecture test, on the sources of `apps/windows` |
| What happens when the rules fail, and when a session's minutes run out, is decided in the core and not in a host. | Tests in `sapiens-application` and `sapiens-domain`; that no host holds a copy, by review. The macOS app shows the end of an invitation's scheduled window before a session from its `minutes`, and a test holds that to the length the core gives the invitation |
| Every third-party crate is on the reviewed list of the crate that uses it. The domain may use `serde` and nothing else; the ports, the application and `sapiens-core` use none; the JSON adapter and the replay adapter use `serde` and `serde_json`; `adapter-windows` uses `windows`; `sapiens-windows` uses the five crates it seals with. A crate with no list may use none. | Architecture test |
| A crate the test does not know fails it. A driven adapter is named `adapter-<what it reads>`: an operating system, or `replay` for recorded sessions. | Architecture test |
| The domain uses no JSON library. | Architecture test |
| The domain, ports and application do not read files, processes, the environment or the network. | Architecture test, partly: see below |
| An adapter reports facts and holds no verdict logic: no thresholds, and no list of names that bears on a finding. Names by which a system identifies its own parts are translation, and an adapter may list them (`adapter-windows/src/firmware.rs`). | Review |
| On macOS, views show what they are given and read nothing; `System/` reads the Mac and translates it into the facts the core asks for, with no judgement about what they mean. | Review. `scripts/check.sh` checks that views import SwiftUI only, and that they name no AppKit, Accessibility or Core Graphics type (its geometry aside) and no type declared in `System/`, `Storage/` or `Observing/Collectors/`. `UI/CompanyLogo.swift` may name `NSImage`, because SwiftUI makes no image from data on macOS 15 |
| On macOS, `Wording/` imports Foundation and nothing else, and names no type declared in `System/`, `Storage/` or `Observing/Collectors/`, so its words can be tested without the interface or the Mac. | `scripts/check.sh` |
| On macOS, the candidate never sees a finding. The report screen is given `ReportTheCandidateSees`, which holds the invitation, the session's summary and what was not covered. Outside `#if DEBUG`, `UI/` and `Wording/` name none of the types and members that reach further: the full report (`SessionReport`, `AppReport`, `ConcludedSession`, `reportAsTheCoreWroteIt`), its findings (`ReportedAiFinding`, `AiFinding`, `AiFindingLevel`, `.finding`), the camera and microphone part (`CameraAndMicrophone`, `CameraAndMicrophoneFinding`, `CameraAndMicrophoneLevel`, `SoftwareDevices`, `.cameraAndMicrophone`), the evidence of a second (`EvidenceThisSecond`, `AppEvidence`, `.evidenceThisSecond`), the finished report the engine keeps, which holds the concluded session and the sealed report (`FinishedReport`), and the engine's state that holds it (`SessionState`, `.finished`). The word finding itself is left alone, because the app may say it. | `scripts/check.sh`, on those names |
| On macOS, every colour, typeface, size, corner and the glass live in `UI/Design/`, with values from the design guideline (`notes/design.html`). No other view writes a colour, a system font or a numeric corner. `site/assets/sapiens.css` is the web copy of the same guideline, and the colours both hold are the same values. | `scripts/check.sh`, for the views; [a site test](../site/tests/colours-of-the-app.test.js), for the colours the app and the stylesheet both hold |
| On macOS, asking whether the interface of macOS 26 is there is done in one place, the glass (`UI/Design/WindowGlass.swift`), and nowhere else. One reading asks for the system's version for a reason of its own: `System/CamerasAndSoundInputs.swift` holds the first macOS its readings were seen working on. | `scripts/check.sh`, for the interface; review, for the reading |
| What Sapiens says uses the product's words: invitation, session, getting ready, rehearsal, finding, not covered. The words no part of it says are listed once, in `core/fixtures/wording/words-never-said.json`, and a check that adds words of its own adds them on top of that list. | `scripts/check.sh`, on the string literals of the core's domain and of the Windows host; [a site test](../site/tests/words-never-said.test.js), on every page and script of the site and every sentence in `core/fixtures/wording/`; the site's tests of its wording, each with words of its own |
| On macOS, no text in `App/`, `UI/` or `Wording/` says a word of that list, nor clock or score, which the check adds; it prints the words when it fails. | `scripts/check.sh`, on the app's string literals |
| Wording the core and the site both say is written once, in `core/fixtures/wording/`: `software-devices.json` holds what else is a software camera and a software microphone, and `words-never-said-of-devices.json` the words no line about a device says. | Tests in `judge/devices.rs` and in `site/tests` |
| On macOS, the full report and the evidence of a second are mirrored for Debug builds only: the types of `Core/CoreTypes+FullReport.swift` and the calls of `CoreSession` that answer with them are inside `#if DEBUG`, and no other code names them outside `#if DEBUG` and `Preview Content/`, so a Release build, which the checks do not build, still compiles. | `scripts/check.sh`, on the names it reads from that file and on those calls |
| On macOS, reading a report as the interviewer, the one development tool in the app, is inside `#if DEBUG`, so a Release build does not contain it. | `scripts/check.sh`, on the names and words of the tool |
| On macOS, a Release build has no default for the site's address and is refused without the https address of the published site, because the address goes into the mail that carries a report. | `scripts/check-site-address.sh`, as a build phase, and `scripts/check.sh`, which tries it on addresses it must refuse and holds `project.yml` to setting the address for Debug only |
| The Mac app takes no third-party dependencies. | Review |

Because each layer is its own crate, the dependency rules are not a lint that can be silenced: a crate cannot use what its manifest does not list.

What the architecture test does, exactly:

- It reads each crate's dependencies from `cargo metadata` and compares them with a list of what that crate may depend on. Dependencies used only by tests are not checked, so a test may use the replay adapter from any layer.
- It checks every non-test dependency that is not ours against the reviewed third-party list of the crate that has it, so an inner crate cannot take an operating-system crate or a cryptography crate, and a new crate starts with none.
- It scans the sources of the three inner crates for `std::fs`, `std::process`, `std::env`, `std::net`, `std::os`, `std::io` and grouped `std::{…}` imports. This catches the obvious ways of reaching the machine, not every way: it would not notice a clock read through `std::time`, for instance.
- It reads every source file of the Windows host (`apps/windows/src`) and fails on a line that names anything of `sapiens_ffi` other than its module `documents`. Tests and examples of the host are not read, so a test may drive a session through the JSON functions to compare the two ways in.
- It reads the root `Cargo.toml` and fails unless both profiles say `panic = "unwind"`. The session a host is given restarts rules that failed, and the C interface turns any other failure into an error reply, which only works when panics unwind; the setting is the default, so without the test it would look redundant and could be removed.

These tests hold what crosses a boundary:

| Test | Holds |
|---|---|
| [C header test](../core/crates/sapiens-core/tests/c_header.rs) | `sapiens_core.h` declares exactly the functions the library exports, each with as many parameters. It does not compare parameter types. |
| [Formats page test](../core/crates/sapiens-core/tests/formats_page.rs) | The JSON examples in [Formats](formats.md) are, value for value, the two files in `core/fixtures/formats/` that the Rust and site tests read. |
| Listed services ([core](../core/crates/sapiens-domain/src/listed/ai_tools.rs), [site](../site/tests/service-marks.test.js)) | `core/fixtures/formats/listed-ai-services.json` is every service the core lists, once, in its order. Every service the site shows by a mark is on it, and each of the ten providers chosen has its mark unless its owner requires a licence. |
| Shared format cases ([core](../core/crates/sapiens-domain/tests/formats.rs), [site](../site/tests/shared-formats.test.js), [app](../apps/macos/Tests/IconFormatTests.swift)) | The core and the site accept and refuse the same invitations and reports, and place every finding in the policy table the same way. The site writes the two links of the invitation as specified as `invitation-links.json` states them, and the core reads that invitation from both. The site's lists of the values of the core's enums (the usage of an app, how a session ends, the levels of a finding and of the camera and microphone part, the software devices stated, the levels of observation and the policies) hold the values `every-field-a-host-sends-and-reads.json` lists for each. The app's test takes the two cases at the icon's limit: the largest icon the app sends is the largest those cases accept, and the core takes it in an origin and refuses one byte more. |
| Sealed report cases ([site](../site/tests/sealed-report.test.js), [app](../apps/macos/Tests/SealedReportTests.swift)) | The site opens or refuses every case in `core/fixtures/formats/sealed-report-cases.json` as the case says, for the reason it gives, and opens the report CryptoKit sealed in `sealed-report-by-cryptokit.json`. It also refuses the sealed report with one byte changed, at every place near either end, which holds its clear part, and at places spaced evenly between, as [one file](../site/tests/places-changed-in-a-sealed-report.js) chooses them, and holds that a report with a finding, one without and one under an edited invitation all seal to the same length. The app's test opens and refuses the same cases with an opener that only the tests have, and opens what the app seals. |
| The app seals, the site opens ([sealing](../scripts/seal-with-the-app.sh), [opening](../scripts/open-what-the-app-sealed.mjs)) | `scripts/check.sh` compiles the app's own sealing code, seals `report.json` under `invitation.json`, and gives the bytes to the site's code, which reads them as the report page reads a file, opens them to the report as specified, and refuses them with no key and with one byte changed in each of about a thousand places. |
| The thresholds page ([check](../scripts/check-thresholds-page.sh)) | Each row of "The numbers, in one place" in [How it works](how-it-works.md#the-numbers-in-one-place) says the value of the constant the rules hold for it, and so do the two sentences of that page that say how long a listed AI tool has to be in use and what "together" is within. A number that only ends or starts with the right one is refused, which the check tries on samples before it reads the page. A constant that is renamed or removed fails the check too, so the row is looked at again. |
| The formats page ([check](../scripts/check-formats-page.sh)) | Each limit [Formats](formats.md) states in a sentence or a row is the one the code holds: the characters shown, the minutes, the lengths of an email address and of what the writer says, the bytes of a logo and of an icon, the bucket, the version of the seal, the most a report unpacks to, and the lengths worked out from them. It also holds the bucket as [Limitations](limitations.md) states it, the only program [How it works](how-it-works.md#the-list) says is listed to change a face or a voice (in the thresholds check), and the crates the Windows host seals with. A constant that is renamed or removed fails the check too. |
| Shared wording ([core](../core/crates/sapiens-core/tests/scenarios.rs), [site](../site/tests/report-readings.test.js), [app](../apps/macos/Tests/WordingFixturesTests.swift)) | `core/fixtures/wording/` holds the words more than one of the site, the Mac app and the Windows host say, read at one locale and time zone: the invitation's words and durations, which the app says too, the reading of reports and of evidence, which only the site says now, and in `report-sending.json` what a candidate is told once the session has ended and the mail that carries the report, which the Mac app and the Windows host both say and [each](../apps/windows/tests/wording.rs) is held to: how it ended, who can open the report, how to send it by hand, the name of the saved file, also for a title that holds what a file name cannot (the cut of a title that is too long is counted in each system's own unit, and each host tests its own), the mail's subject, and the title put on one line. `afterTheSession` there is what the Windows console says after the session in the words of the Mac app's report screen (how much was observed and how it ended, that everything was covered, the heading of what was not). The mail's body differs: the Mac app attaches the file, and the `mailto:` draft of the Windows host cannot, so its two bodies, which name the file without saying it is attached, with and without the address of the report page, are entries of their own there. A duration there is also how the core writes one. Each report read there is the one a scenario gives: the core test fails when a change to the rules leaves it stale. |
| The app in a release ([name](../scripts/name-of-the-app-in-a-release.sh)) | The release scripts write the app under the file name the join page downloads, `NAME_OF_THE_APP_IN_A_RELEASE` in `site/assets/repository.js`, which they read from there. `scripts/check.sh` fails when that name cannot be read. |
| The oldest macOS ([check](../scripts/check.sh)) | The join page and the details page, which a candidate reads to know whether their Mac will do, and [Building](building.md) and [Limitations](limitations.md) name as the oldest macOS the app runs on the deployment target `apps/macos/project.yml` gives it. |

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
   - the `// SAFETY:` line the Rust linter requires directly above every `unsafe` block in `adapter-windows` (`clippy::undocumented_unsafe_blocks`, denied in that crate's `lib.rs`). It says in a sentence or two why that call is sound, and nothing else;
   - the shebang line of a shell script (`#!/bin/sh`), and shellcheck directives (`# shellcheck disable=…`), with no reason written after one;
   - the preprocessor lines of the C header (`#ifndef`, `#define`, `#include`, `#ifdef`, `#endif`), and the `#include?` line of an `.xcconfig` file. These are directives and not comments; they are listed so that nobody removes one as a comment.

Nothing else: no explanatory comments, no documentation comments (`///`, `//!`, `/** */`), no section dividers (`// MARK:` included), no commented-out code, no TODO or FIXME notes. A `Cargo.toml` and `.gitignore` carry no comment at all.

One kind of file is left as it is: a mark in `site/assets/service-marks/` or `site/assets/platform-marks/` is kept as its owner publishes it, with whatever comment it came with, because an owner's terms can ask for the file unmodified.

**Enforced by `scripts/check-comments.sh`**, which `scripts/check.sh` runs first, over every file git tracks or would track, outside `.claude/`, `.zoner/`, `notes/` and the marks. It refuses a source file whose licence line is missing, is on another line or has more on it, and every comment that is not one of the kinds above, at the start of a line or after code: in a shell script, a YAML file and a `Cargo.toml` that is a `#` outside quoted text, in a page of the site also `//` outside quoted text inside a `script` element, and in a property list or an entitlements file an XML comment. In `.gitignore` a comment can only start a line. JSON, the documents, the images, `Cargo.lock` and `LICENSE` are not read: JSON has no comment, and the others are not code. A file of any other kind is refused until the script is told which comments it may carry. It reads the text literals of Rust, Swift and JavaScript, so that `//` inside an address or a regular expression is not taken for a comment, and in Rust it lets through a `# Errors` or `# Safety` heading and the lines directly under it, and, in `adapter-windows/src/win32/` only, a `// SAFETY:` reason whose next statement opens an `unsafe` block. Before it reads the tree, `scripts/try-the-comment-check.sh` holds it to samples of each kind of file that it must accept and must refuse. Two things are left to review: that a required section says nothing more than the linter asks, and the two pages in `notes/`, which are working documents. When the maintainers define the comments about intellectual property, the script has to learn them.

What a comment would have said goes where it cannot drift from the code:

- **A name.** A value's name carries its unit and meaning (`secondsBetweenAutosaves`, not `interval`); a function is named for what it does; a boolean reads as a statement.
- **Structure.** A step that needed a heading becomes a function; a group of members that needed a divider becomes an extension or a type; a flag or a magic value becomes an enum or a named constant.
- **A test.** A behaviour that must not be simplified away is pinned by a test whose name states it.
- **`docs/`.** A design explanation that no name can carry is written in the page a reader would look in, where it can be read without opening the code. Work that is still to be done goes in the issue tracker.

## Code

**Rust**

- `cargo fmt` with the repository's `rustfmt.toml`; `cargo clippy` with pedantic lints and warnings as errors. The lints that are allowed are listed in the root `Cargo.toml`. Two of them need their reason said: the two cast lints (`cast_possible_truncation`, `cast_precision_loss`) are allowed because evidence text is built from many small counts, and those casts are bounded by the sizes of the windows the rules look back over; `struct_excessive_bools` is allowed because the records that cross the boundary are plain facts about a window, an app or a machine. Enforced by `scripts/check.sh`.
- A lint switched off for one item says why in the attribute itself, which needs no comment: `#[expect(clippy::cast_sign_loss, reason = "…")]`. `expect` and not `allow`, so that the exemption fails the check once it is no longer needed; `allow` only where the item is not built on every system. Linter: `clippy::allow_attributes_without_reason` is denied in the root `Cargo.toml`.
- `unsafe` appears in three places and nowhere else: in `sapiens-ffi` and `sapiens-core`, the two crates that speak the C interface, and in `adapter-windows/src/win32/`, where the adapter calls Windows. It was decided that an operating-system adapter may call the system directly through its bindings, because a safe binding crate for everything the adapter reads would be one more third-party crate to review. Compiler: `sapiens-domain`, `sapiens-ports`, `sapiens-application`, `adapter-replay` and both roots of the Windows host (`apps/windows/src/lib.rs` and `main.rs`) carry `#![forbid(unsafe_code)]`. `adapter-windows` cannot carry `forbid`, which nothing can relax: its `lib.rs` carries `#![deny(unsafe_code)]` and allows it on `mod win32` alone, so the port implementations and what is decided without Windows (`program.rs`, `firmware.rs`) stay safe.
- A reader learns why each `unsafe` use is sound from the nearest of two places. In the C interface it is the `# Safety` section of the public function, which states what the caller must hold; the blocks inside only pass that on. In `adapter-windows/src/win32/` every `unsafe` block has a `// SAFETY:` line, which the linter refuses the crate without, and every system call sits in a small safe function named for what it reads (`thread_and_pid_of`, `place_of`, `system_metric`, `sessions_of`), so the rest of the module calls those and each reason is stated once. A block holds the calls one reason covers and no other code.
- No `unwrap`, `expect` or `todo!` outside tests. A function that cannot fail has no way to; one that can returns a `Result` or an honest default. Clippy: the workspace denies all three, `clippy.toml` allows `unwrap` and `expect` in tests, and each crate under a `tests/` folder allows them in its first lines.
- Counts that come from a host are added with saturating arithmetic. A host can send anything. Tests.
- A tuning number is a named constant at the top of the file that uses it.

**Swift**

- The types in `Core/CoreTypes.swift` and `Core/CoreTypes+FullReport.swift` mirror the core's JSON field for field, under the core's names. The one exception is the core's `Environment`, which is `MachineEnvironment` in Swift because SwiftUI already has an `Environment`. Change them together with the Rust types, in one change. The core refuses fields it does not know, which catches a renamed field. A field added on the Rust side is caught by `core/fixtures/formats/every-field-a-host-sends-and-reads.json`: [a test of the core](../core/crates/sapiens-ffi/tests/every_field_a_host_sends_and_reads.rs) states every field of the snapshot, the environment, an origin and the evidence of a second with no default, writes the replies to `begin` and to reading an invitation link, and lists every value of each enum a host mirrors through an exhaustive `match`, so it stops compiling when a field or a value is added and then fails until the file is rewritten, and [a test of the app](../apps/macos/Tests/CoreTypesMirrorTheCoreTests.swift) holds what `CoreTypes.swift` sends and reads to that file and to the report as specified, field for field and value for value. The site mirrors the enums a report and an invitation carry too (in `report.js`, `observation.js` and `policy.js`), and [a site test](../site/tests/shared-formats.test.js) holds each of its lists to the same file, value for value.

**Naming**

- A boolean reads as a statement: `is_`, `has_` or `can_` in Rust, `is`, `has` or `can` in Swift, or a verb in the third person or the past tense, with a modal where it needs one (`uses_ai`, `listens`, `allows`, `holds`, `takesALink`, `was_never_in_active_or_passive_use`, `may_be_signed_outside_its_own_file`). Never a bare noun or an imperative: a function named as a command that also answers with a boolean is a command, and is named for what it does (`advance`).
- A limit is named by a plain superlative and what it bounds, with its unit, in all three languages: `MOST_` and `FEWEST_` for a count (`MOST_ICON_BYTES`, `mostProcessesListed`), `LONGEST_` and `SHORTEST_` for a length (`SHORTEST_USABLE_SIDE_POINTS`), `LEAST_` for a share or a ratio (`LEAST_ACTIVE_SHARE_AFTER_INPUT`). Never `MAX`, `MIN`, `MAXIMUM` or `MINIMUM`, so that a search for the superlatives finds every limit.
- One concept has one name, in Rust, in Swift, in JavaScript and on the wire. A wire name is the camelCase form of the Rust field, written by the `rename_all` attribute and never by a rename of one field.
- The network observer and the network extension are two names for two sides of one thing. The network observer is what the candidate is told about and what the app's own state, screens and side of the conversation with the extension are named for (`NetworkObserverState`, `NetworkObserverSteps`, `NetworkObserverRegistration`). The network extension is what macOS installs, and code that asks macOS about it, installs it or removes it is named for it, as are the two halves of the protocol it speaks (`NetworkExtensionSetup`, `NetworkExtensionRemoval`, `NetworkExtensionFacts`, `NetworkExtensionService`, `NetworkExtensionClient`). A pair that does opposite things to the same object carries the same word.
- An app and a program are two things. An app is what the report gives a row to: everything that ran under one name (`apps`, `cpuByApp`). A program is one executable file, and an app can have several (`ProgramName`, `program.rs`, `split-across-programs.json`). A process is one running instance of a program, known by its process id, and one program can run as several processes, each with its own parent and time of creation (`RunningProcesses`, `RunningProcess`). Neither word stands in for the other in a name: in code, on the wire or in a fixture. One name is an exception: the report's `programsByName` (`programs_by_name` in Rust) holds apps, each one that ran under the name of a program made to change a face or a voice, and it keeps its name because it is part of the report format, which version 2 already writes. The sentences people read are plain English and may say program for what ran ("what this program did", "a program that runs AI models on this computer").
- Where a connection goes is a destination, never a host. A host is the program that links the core.
- What the machine could not read is "not covered" in the product, on the wire and in the report (`notCovered`, `not_covered_by_the_machine`). One entry of that list is a blind spot (`BlindSpot`, `blind_spot.rs`), which is the only thing that name is given to. The rule that keeps the entries over a session is the coverage (`judge/coverage.rs`, and `LiveCoverage` in Swift).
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
- **Some names still cover several things.** "Session" is the session a candidate runs, the object a host holds for it, and the part of the report that says when it ran; "verdict" is used in these pages and in the descriptions of scenarios for what the rules conclude about an app, which in the code, in its tests and in the names of fixtures is evidence and a finding, where evidence is what the rules say about an app in a second and the lines that support a finding, and never that an app did something, which is activity.
- **Several files hold more than one thing**, `Core/CoreTypes.swift` above all, which holds every type that mirrors the core's JSON and that a Release build needs.
