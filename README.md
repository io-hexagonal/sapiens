<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/wordmark-dark.png">
    <img src="docs/assets/wordmark.png" alt="Sapiens" width="520">
  </picture>
</p>

<p align="center">
  <a href="docs/features.md">Features</a> ·
  <a href="docs/how-it-works.md">How it works</a> ·
  <a href="docs/privacy.md">Privacy</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="docs/building.md">Building</a> ·
  <a href="LICENSING.md">Licensing</a>
</p>

# Sapiens

Sapiens runs on a candidate's computer during a remote technical interview and shows, with its reasoning, whether any app on that computer looks like a hidden AI assistant.

Tools that whisper answers during interviews work by staying out of sight: a window that screen sharing cannot capture, a microphone listening to the call, a model answering in the background. A list of known tool names catches none of the ones that were renamed yesterday. Sapiens looks at behaviour instead. It reads six surfaces of every running app and judges what they add up to.

| Surface | What Sapiens reads | What it never reads |
|---|---|---|
| Display | Which windows exist, and which hide from screen capture | Window contents |
| Focus and input | Which app has focus; counts of keys, clicks and scrolls | Which keys were pressed |
| Processor | How busy each app is | Memory contents |
| Network | Which app opened a connection, and to which host | Anything sent or received |
| Audio | Which apps are playing sound | The sound |
| Microphone | Which apps are using the microphone | The audio |

## What you get

Every app is given a plain assessment of how it is being used, any privacy flags, and, only when the evidence supports it, one of three AI findings:

| Finding | Means |
|---|---|
| **Uses AI services** | The app contacted an AI service in the open. |
| **Worth a closer look** | Something short of the next level that still deserves attention. The evidence says exactly what. |
| **Likely hidden AI assistant** | The app uses AI and, for a sustained time, had windows on screen that screen capture cannot see. |

Each finding lists the evidence it rests on, in words, with durations. Sapiens also says what it could not see (a second display, a missing permission, a virtual machine), because a quiet result means little when the view was blocked.

**A finding is evidence for a person to weigh. It is never proof, and Sapiens is built not to accuse honest setups:** a video call app with a hidden toolbar, a password manager, a dictation tool and an editor with a coding assistant each have a recorded scenario that must come out clean. See [How it works](docs/how-it-works.md).

## Status

| Part | State |
|---|---|
| Rules and verdicts (the core) | Working, and covered by tests and recorded scenarios |
| macOS app | Working; the interface is being redesigned |
| Windows | Written, never run: a console host and the readings of windows, processes, audio, focus and input exist and compile for Windows, but nobody has tried them on a Windows machine, and connections and camera and microphone devices are not read. [Help wanted](docs/porting-to-windows.md) |

## Quick start

The core builds and tests on macOS, Windows and Linux with nothing but [Rust](https://rustup.rs):

```sh
sh scripts/check.sh core
```

The macOS app also needs Xcode, [XcodeGen](https://github.com/yonaskolb/XcodeGen) and an Apple developer team for signing. See [Building](docs/building.md).

## How the repository is laid out

```
core/                 the part that does not know which system it runs on (Rust)
  crates/               the rules, the ports, and the adapters
  fixtures/scenarios/   recorded sessions with the verdict each must get
apps/
  macos/              the macOS app (SwiftUI) and its network extension
  windows/            the Windows host, a console program not yet run on Windows
docs/                 what you are reading
scripts/              build and check
```

## Documentation

- [Features](docs/features.md): what the app does today.
- [How it works](docs/how-it-works.md): the rules, their thresholds, and why they are fair.
- [Privacy](docs/privacy.md): what is read, what is stored, what never leaves the computer.
- [Limitations](docs/limitations.md): what Sapiens cannot see.
- [Architecture](docs/architecture.md): the layers, the ports and the protocol.
- [Conventions](docs/conventions.md): the rules contributions are held to.
- [Scenarios](docs/scenarios.md): how behaviour is specified and tested.
- [Porting to Windows](docs/porting-to-windows.md): where to start.
- [Building](docs/building.md): from a clean checkout to a running app.

## Licence

Sapiens is open source under the [GNU Affero General Public License, version 3](LICENSE). A commercial licence is available for products that cannot meet its terms. [LICENSING.md](LICENSING.md) explains both in plain words.
