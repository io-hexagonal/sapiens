# Building

## The core

The rules, the ports, the adapters and the Windows host are one Rust workspace. It builds and tests on macOS, Windows and Linux.

You need [Rust](https://rustup.rs) (stable).

```sh
sh scripts/check.sh core
```

That runs formatting, lints with warnings as errors, and the tests in both the debug and the optimised build. On Windows, without a POSIX shell, run the same steps by hand:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --release
```

## The macOS app

You need, in addition:

- macOS 15 or later, and Xcode
- [XcodeGen](https://github.com/yonaskolb/XcodeGen) (`brew install xcodegen`)
- an Apple developer team. The network extension cannot run unsigned.
- the Intel Rust target, for Release builds: `rustup target add x86_64-apple-darwin`

### 1. Set your signing team

Create `apps/macos/Config/Signing.local.xcconfig` with your own two lines. The file is ignored by git, so your team never ends up in a commit.

```
DEVELOPMENT_TEAM = ABCDE12345
BUNDLE_ID_PREFIX = com.yourname
```

### 2. Generate the project and build

The Xcode project is generated from `apps/macos/project.yml` and is not checked in.

```sh
cd apps/macos
xcodegen generate
xcodebuild -project Sapiens.xcodeproj -scheme Sapiens -derivedDataPath build build
```

Or open `Sapiens.xcodeproj` in Xcode and run. Building the app builds the Rust core first, through `scripts/build-core.sh`.

### 3. Run it from /Applications

macOS only loads a system extension from an app in `/Applications`.

```sh
ditto build/Build/Products/Debug/Sapiens.app /Applications/Sapiens.app
open /Applications/Sapiens.app
```

The app asks for a permission only when you press its button, and each is optional in the sense that Sapiens reports what it cannot see without it:

| Permission | For |
|---|---|
| Network extension (System Settings, once) | Which app opened which connection |
| Accessibility | Which app has keyboard focus, so that focus moving to a panel or overlay is seen |
| Screen & System Audio Recording | Only so that macOS says truthfully which windows hide from screen sharing. Without it, macOS reports every window of every other app as hidden, so Sapiens takes no window to be hidden and reports that it could not tell. The app never captures the screen or reads what is on it |

### The site's address

The app links to the site, for instance "Read how it works" on the invitation. It reads the address from the `SapiensSiteAddress` key of its `Info.plist`, which is set from the `SAPIENS_SITE_ADDRESS` build setting in `apps/macos/project.yml`. It is `http://127.0.0.1:8765` by default, for a site served on your own Mac:

```sh
cd site
python3 -m http.server 8765 --bind 127.0.0.1
```

A release build sets `SAPIENS_SITE_ADDRESS` to the address where the site is published, for example `xcodebuild … SAPIENS_SITE_ADDRESS=https://example.github.io/sapiens`.

### Reading a report as the interviewer

A Debug build, which is what Xcode and the commands above build, adds one quiet action to the report screen, after a rehearsal and after a session: "Read it as the interviewer", beside a "Development build" label, so that a screenshot of it cannot pass for the screen candidates see. It opens the site's report page, at [the site's address](#the-sites-address), with the saved report file already loaded, so you read your own rehearsal as the interviewer would without dragging the file onto the page.

The report travels in the address after the `#`, as base64url (the URL alphabet, no padding) of the saved file's exact bytes, the same way an invitation travels to the join page. A browser never sends that part of an address to a server, and the page takes it out of the address once it has read it. The report is not compressed: base64url makes it a third longer, so the report in [Formats](formats.md#the-report) (1,473 bytes) makes a link of 1,994 characters on `http://127.0.0.1:8765`, and a report of tens of kilobytes a link of tens of thousands, which browsers open without trouble.

**A Release build does not contain this action.** Its code and its words are inside `#if DEBUG`, which only the Debug configuration sets, and `scripts/check.sh` fails when any of them appears outside it. Build what candidates get with the Release configuration:

```sh
xcodebuild -project Sapiens.xcodeproj -scheme Sapiens -configuration Release -derivedDataPath build build
```

### Looking at every screen

Each screen of the app can be drawn to a PNG, one file for each screen and state, with the fixtures in `apps/macos/Sapiens/Preview Content/`. The tests in `apps/macos/ScreenTests` do it when `SAPIENS_RENDER_SCREENS` names a folder, and skip otherwise:

```sh
cd apps/macos
TEST_RUNNER_SAPIENS_RENDER_SCREENS=/tmp/sapiens-screens xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
    -derivedDataPath build test -only-testing:SapiensScreenTests
```

`xcodebuild` passes a variable to the tests without its `TEST_RUNNER_` prefix. The images are drawn by SwiftUI's `ImageRenderer`, over the backdrop image in `docs/assets/`. They show the layout, the words and the colours. They do not show the glass as it looks over a real desktop: the renderer draws the material over the backdrop inside the image, not over what is behind the window.

### Changing the network extension

macOS keeps running the old copy of a system extension until its version changes. After editing anything in `apps/macos/NetworkExtension`, raise `CURRENT_PROJECT_VERSION` for the extension in `apps/macos/project.yml`.

### Why the project is configured the way it is

A few settings in `apps/macos/project.yml` look odd until you know the reason.

| Setting | Reason |
|---|---|
| The app is not sandboxed | Reading which app has keyboard focus through Accessibility is not possible from a sandboxed app. |
| Signing uses a development team, never ad hoc | macOS will not load a network extension that is signed ad hoc. |
| The extension's version is part of its service name | When macOS swaps in a new version of an extension, the old one still owns its name for a moment, and a new one with the same name cannot claim it until a restart. A name that changes with the version avoids that. |
| Script sandboxing is off for the build | The build runs `cargo`, which reads and writes outside Xcode's build folder. |
| The test target `SapiensCoreTests` compiles `Sapiens/Core`, `Sapiens/Wording`, the few files of the engine and its states, the files of `Sapiens/Storage` it needs, and a few value files from `Sapiens/System` that read nothing | The tests exercise the bridge to the core, the session's lifecycle and the words, and build without the rest of the app. |
| The test target `SapiensScreenTests` compiles the whole app except its entry point | It draws the screens, which need the app's views, its asset catalog and the objects the views are given. It is not hosted by the app, so testing never opens the app. |
| Reading a report as the interviewer is inside `#if DEBUG` | It shows the candidate what the interviewer reads, which a candidate must never be shown. It is for whoever builds the app to check their own sessions. |
| `Preview Content` is a development asset path, and its Swift file is built only for debugging | The fixtures it reads come from the repository by their path on the Mac that builds, so they must never reach a release. |

## Everything at once

```sh
sh scripts/check.sh
```

The core checks, then the macOS app's build and tests, which play every [recorded scenario](scenarios.md) through the real library.

## The Windows host

```sh
cargo run -p sapiens-windows
```

It builds and runs on any system today, because its adapters do not read Windows yet. See [Porting to Windows](porting-to-windows.md).

## Where things end up

| Path | What |
|---|---|
| `target/` | Rust build output |
| `target/apple/libsapiens_core.a` | The core, as the macOS app links it |
| `apps/macos/build/` | Xcode build output |
| `~/Library/Application Support/Sapiens/Reports/` | The report of each session run under an invitation, one `.sapiens.json` file each |
| `~/Library/Application Support/Sapiens/Rehearsals/` | The report of each rehearsal |
| `~/Library/Application Support/Sapiens/Held invitation.json` | The invitation the candidate agreed to, until its session ends or it is declined |
