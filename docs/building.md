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

Opened from anywhere else (a build folder, Downloads or a disk image), Sapiens offers **Move to Applications**: the primary action on the first screen, and the first step of the network observer on getting ready, in the same words on both. It copies the app to `/Applications/Sapiens.app` beside the destination and swaps it in, after a short confirmation that names the version of any older Sapiens it replaces. Then it opens the copy in Applications once this one has quit, and quits. An invitation the candidate has agreed to survives, because it is held in `Held invitation.json` ([Privacy](privacy.md#what-the-evidence-rules-read)). From a disk image or another read-only copy, it says to use the copy in Applications from now on. If macOS refuses the copy, or it fails, it says so and offers Show in Finder, to drag Sapiens into Applications instead. The copy keeps the original's quarantine, so Gatekeeper may ask once more when the copy in Applications opens. The file work is `Sapiens/System/ApplicationsFolderCopy.swift`, tested with temporary folders; reopening is `Sapiens/System/AppReopening.swift`.

The app asks for a permission only when you press its button, and each is optional in the sense that Sapiens reports what it cannot see without it:

| Permission | For |
|---|---|
| Network extension (System Settings, once, then an alert) | Which app opened which connection. Getting ready shows its steps: move Sapiens to Applications, allow the extension in System Settings › General › Login Items & Extensions › Network Extensions (macOS asks for the password), then click Allow in the alert "“Sapiens” Would Like to Filter Network Content". Without it, the session can still start, after a sheet that says the report will list network connections as not covered |
| Accessibility | Which app has keyboard focus, so that focus moving to a panel or overlay is seen |
| Screen & System Audio Recording | Only so that macOS says truthfully which windows hide from screen sharing. Without it, macOS reports every window of every other app as hidden, so Sapiens takes no window to be hidden and reports that it could not tell. The app never captures the screen or reads what is on it |

"Open System Settings" opens the Network Extensions sheet with the address macOS's own `sysextd` builds, `x-apple.systempreferences:com.apple.ExtensionsPreferences?extensionPointIdentifier=com.apple.system_extension.network_extension.extension-point&extensionIdentifier=<the extension's bundle identifier>`. Apple does not document it, so when System Settings does not understand the query it opens Login Items & Extensions, and the row names the full path. The privacy panes use `com.apple.settings.PrivacySecurity.extension`, the form `EndpointSecurity/ESClient.h` documents for macOS 13 and later, before the older `com.apple.preference.security`.

Sapiens cannot tell through a public interface whether another app's content filter is on: `NEFilterManager` reads only its own configuration. When setting up fails for a reason it does not know, Details says where other apps' content filters are listed, in System Settings › Network.

### The site's address

The app links to the site, for instance "Read how it works" on the invitation. It reads the address from the `SapiensSiteAddress` key of its `Info.plist`, which is set from the `SAPIENS_SITE_ADDRESS` build setting in `apps/macos/project.yml`. In a Debug build it is `http://127.0.0.1:8765`, for a site served on your own Mac:

```sh
cd site
python3 -m http.server 8765 --bind 127.0.0.1
```

A Release build has no default, because the address goes into the mail that carries a report: the page the interviewer is told to open. It sets `SAPIENS_SITE_ADDRESS` to the address where the site is published, for example `xcodebuild … -configuration Release SAPIENS_SITE_ADDRESS=https://sapiens.example`. `scripts/check-site-address.sh` runs as the first phase of the build and stops a Release build whose address is not set, is not `https`, or is the Mac's own (`localhost`, `127.…`, `[::1]`); `scripts/check.sh` tries it on each of those. The address should be a domain of the site's own and not a GitHub Pages project address, for the reason [The site](site.md#publishing) gives.

### Reading a report as the interviewer

A Debug build, which is what Xcode and the commands above build, can rehearse: "Rehearse alone" on the first screen and on getting ready runs the observing without an invitation being used, and a Release build has no such action. A Debug build also adds one quiet action to the report screen, after a rehearsal and after a session: "Read it as the interviewer", beside a "Development build" label, so that a screenshot of it cannot pass for the screen candidates see. It opens the site's report page, at [the site's address](#the-sites-address), with the report already loaded, so you read your own rehearsal or session as the interviewer would without dragging a file onto the page.

The saved file of a session is sealed, and the browser that opens the page need not hold its reading key, so the action does not pass the saved file. It passes the report as the core wrote it, which the app still holds while the report screen is shown; nothing unsealed is written to disk for it. The page reads a plain report as [not sealed](formats.md#opening) and says so above it. To read the sealed file as an interviewer does, make the invitation on the site in the same browser and drop the `.sapiens` file onto the report page.

The report travels in the address after the `#`, as base64url (the URL alphabet, no padding) of the exact bytes the core wrote, the same way an invitation travels to the join page. A browser never sends that part of an address to a server, and the page takes it out of the address bar once it has read it; the browser's history keeps the address it was opened with, so the report of a development build stays readable there until that history is cleared. The report is not compressed: base64url makes it a third longer, so a report of a few kilobytes, like the one in [Formats](formats.md#the-report), makes a link of a few thousand characters, and a report of tens of kilobytes a link of tens of thousands, which browsers open without trouble.

**A Release build does not contain this action.** Its code and its words are inside `#if DEBUG`, which only the Debug configuration sets, and `scripts/check.sh` fails when any of them appears outside it. Build what candidates get with the Release configuration:

```sh
xcodebuild -project Sapiens.xcodeproj -scheme Sapiens -configuration Release -derivedDataPath build \
    SAPIENS_SITE_ADDRESS=https://sapiens.example build
```

Without `SAPIENS_SITE_ADDRESS` that build stops at its first phase and says why ([The site's address](#the-sites-address)).

### Releasing

One command builds what candidates download, from the commit that is checked out:

```sh
sh scripts/release.sh
```

It builds the Release configuration in a separate tree of `HEAD`, so nothing uncommitted reaches a release, signs the app and its network extension with a Developer ID, has Apple notarise it, staples the ticket, and asks Gatekeeper whether it would open. The result is `apps/macos/build/release/Sapiens.zip`, with the app beside it, and the script prints its version, its commit and its SHA-256. Nothing is published.

```sh
sh scripts/release.sh publish
```

does the same and then makes the GitHub release `v<MARKETING_VERSION>` with that file, through `gh`. Before it builds, it refuses when tracked files have changes that are not committed, when `HEAD` is not on `origin/main`, and when that version is already released; raise `MARKETING_VERSION` for both targets in `apps/macos/project.yml` for a new one. After it has released, it asks for the address the join page leads to without signing in, and fails when the answer is not 200, which is what a private repository gives ([The site](site.md#how-the-code-is-laid-out)).

Both read five lines from `apps/macos/Config/Release.local`, which git ignores:

```
SITE_ADDRESS = https://sapiens.example
BUNDLE_ID_PREFIX = com.yourname
TEAM = ABCDE12345
SIGNING_IDENTITY = <the SHA-1 of your Developer ID Application certificate, from "security find-identity -v -p codesigning">
NOTARY_PROFILE = <the name you gave "xcrun notarytool store-credentials">
```

The signing identity is the certificate's SHA-1 and not its name, because a keychain can hold two certificates of one name and `codesign` then refuses to choose. The team needs a Developer ID provisioning profile for the app and one for the extension, with the network extension capability; Xcode fetches them while the script runs.

`scripts/release.sh` gives those lines to `scripts/release-macos.sh`, which does the work. `scripts/release-macos-without-network-observer.sh` takes the same values without the team, and makes an app with no network extension, for a team that has no such profile.

### Looking at every screen

Each screen of the app can be drawn to a PNG, one file for each screen and state, with the fixtures in `apps/macos/Sapiens/Preview Content/`. The tests in `apps/macos/ScreenRenders` do it when `SAPIENS_RENDER_SCREENS` names a folder, and skip otherwise:

```sh
cd apps/macos
TEST_RUNNER_SAPIENS_RENDER_SCREENS=/tmp/sapiens-screens xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
    -derivedDataPath build test -only-testing:SapiensScreenRenders
```

`xcodebuild` passes a variable to the tests without its `TEST_RUNNER_` prefix. The images are drawn by SwiftUI's `ImageRenderer`, over the backdrop image in `docs/assets/`. They show the layout, the words and the colours. They do not show the glass as it looks over a real desktop: the renderer draws the material over the backdrop inside the image, not over what is behind the window.

### Changing the network extension

macOS keeps running the old copy of a system extension until its version changes. After editing anything in `apps/macos/NetworkExtension`, raise `CURRENT_PROJECT_VERSION` for the extension in `apps/macos/project.yml`.

### Why the project is configured the way it is

A few settings in `apps/macos/project.yml`, and a few lines of `scripts/build-core.sh`, which every target runs before it compiles, look odd until you know the reason. Neither file explains itself in comments ([Conventions](conventions.md#comments)), so the reasons are here.

| Setting | Reason |
|---|---|
| The app is not sandboxed | Reading which app has keyboard focus through Accessibility is not possible from a sandboxed app. |
| Signing uses a development team, never ad hoc | macOS will not load a network extension that is signed ad hoc. |
| The extension's version is part of its service name | When macOS swaps in a new version of an extension, the old one still owns its name for a moment, and a new one with the same name cannot claim it until a restart. A name that changes with the version avoids that. |
| Script sandboxing is off for the build | The build runs `cargo`, which reads and writes outside Xcode's build folder. |
| The rules are linked as a static library, with the core's C header as the bridging header | The rules live in the Rust workspace at the top of the repository. `scripts/build-core.sh` builds one slice of the library for each architecture Xcode asks for and joins them into `target/apple/libsapiens_core.a`; cargo rebuilds only what changed. It is safe to run by hand. |
| The scripts put `~/.cargo/bin` and Homebrew's folders in front of `PATH` | Xcode runs a script with a bare `PATH`, on which Rust is not found. `scripts/look-where-rust-and-homebrew-are-installed.sh` is that one line; `build-core.sh` reads it, and so does `check.sh`, which also finds XcodeGen, Node and zoner there. |
| `build-core.sh` starts itself again under `lockf`, so that one run builds at a time | Xcode runs it for several targets at once. Cargo makes the runs wait for one another while it compiles, but each time it finishes it puts the library in place again, by removing the file and linking it anew, and a run that had just finished then found no file to join: `lipo: can't open input file`. Under the lock no run joins while another run's cargo is at work. |
| `build-core.sh` joins the slices into a file beside the library and moves it into place | Another target may be linking the library at that moment. A move replaces it in one step, so no build links a half-written library. |
| The test target `SapiensUnitTests` compiles `Sapiens/Core`, `Sapiens/Wording`, the few files of the engine and its states, the files of `Sapiens/Storage` it needs, a few value files from `Sapiens/System` that read nothing, and `ApplicationsFolderCopy`, which works only in the folders it is given | The tests exercise the bridge to the core, the session's lifecycle, the words and the move to Applications in temporary folders, and build without the rest of the app. |
| The test target `SapiensScreenRenders` compiles the whole app except its entry point | It draws the screens, which need the app's views, its asset catalog and the objects the views are given. It is not hosted by the app, so testing never opens the app. |
| Reading a report as the interviewer is inside `#if DEBUG` | It shows the candidate what the interviewer reads, which a candidate must never be shown. It is for whoever builds the app to check their own sessions. |
| `Preview Content` is a development asset path, and its Swift file is built only for debugging | The fixtures it reads come from the repository by their path on the Mac that builds, so they must never reach a release. |

## Everything at once

```sh
sh scripts/check.sh
```

The [comment rule](conventions.md#comments) over every file, the core checks, the site's tests, the rules the app's source is held to, then the macOS app's build and tests, which play every [recorded scenario](scenarios.md) through the real library. It ends with the number of tests each of the app's two test bundles ran; the screen bundle skips its tests unless it is asked to draw the screens.

## The Windows host

```sh
cargo run -p sapiens-windows -- "<the invitation link>"
```

It shows the invitation, asks for agreement, runs the session until its minutes run out, the candidate types `end` and then `end` again to the question it asks, or the console is closed, and saves the sealed report in `%LOCALAPPDATA%\Sapiens\Reports`. A report never replaces an earlier one: a second report of the same title and day is saved with ` 2` after the date, as the Mac app names it. When that folder cannot take the file, the host says why, tries the folder it was opened in, and then asks for a folder until the report is saved or the candidate types `discard`; it holds the sealed report all the while. On Windows it then opens an email draft to the interviewer and shows the file, to be attached by hand.

Two environment variables are read when the host is compiled, and neither is needed to build it:

- `SAPIENS_SITE_ADDRESS` is the address of the published site, the same setting the Mac app is built with ([The site's address](#the-sites-address)). The host adds `report/` to it, as the app does, and the mail gives that page. `apps/windows/build.rs` runs `scripts/check-site-address.sh`, the check of the Mac app's Release build, on a release build that sets it, and refuses the build when the check refuses the address, so only the https address of a published site goes into the mail of a release build. That needs `sh`. A debug build puts the address it was given into the mail, as a Debug build of the Mac app does. Built without the variable, the mail says to open Sapiens' report page and gives no address.
- `SAPIENS_BUILD` is the build identifier the report states in [`writtenBy.build`](formats.md#which-sapiens-wrote-it). Built without it, the report says `unknown`. A value the format does not allow is refused when the host is compiled, by `apps/windows/build.rs` with the rule the host itself holds it to (`src/this_build.rs`), so no build can start a session whose report it cannot write.

It builds and runs on any system. Off Windows its adapters observe nothing and say so, which is how the session, the seal and the file are tested on a Mac. To check on a Mac that the Windows code still compiles, add the target once, and `scripts/check.sh` lints it from then on:

```sh
rustup target add x86_64-pc-windows-msvc
```

Nobody has run it on Windows yet. See [Porting to Windows](porting-to-windows.md).

## Where things end up

| Path | What |
|---|---|
| `target/` | Rust build output |
| `target/apple/libsapiens_core.a` | The core, as the macOS app links it |
| `apps/macos/build/` | Xcode build output |
| `apps/macos/build/release/` | The signed and notarised app of the last `scripts/release.sh`, and `Sapiens.zip`, the file a release carries |
| `~/Library/Application Support/Sapiens/Reports/` | The report of each session run under an invitation, sealed, one `.sapiens` file each |
| `~/Library/Application Support/Sapiens/Rehearsals/` | The report of each rehearsal, one `.sapiens.json` file each, not sealed and with no finding in it |
| `~/Library/Application Support/Sapiens/Held invitation.json` | The invitation the candidate agreed to, until its session ends or it is declined |
