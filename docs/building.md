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
| The test target compiles `Sapiens/Core` and one file from `Sapiens/System` | The tests exercise the bridge to the core and nothing else, so they build without the rest of the app. |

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
| `~/Library/Application Support/Sapiens/store.json` | The session record, on the Mac where the app runs |
| `~/Library/Application Support/Sapiens/Reports/` | The report of each session run under an invitation, one `.sapiens.json` file each |
| `~/Library/Application Support/Sapiens/Rehearsals/` | The report of each rehearsal |
