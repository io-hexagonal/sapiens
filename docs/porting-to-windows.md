# Porting to Windows

The Windows port has been started in the one way that matters most: its place in the architecture is fixed, and the rules it will feed are finished and tested. What is missing is the code that reads Windows.

This page is for whoever picks that up. The same steps apply to any other system.

## What exists

| Piece | Where | State |
|---|---|---|
| The rules | `core/crates/sapiens-domain` | Done. Identical on every system. |
| The ports | `core/crates/sapiens-ports` | Done. This is the contract an adapter fulfils. |
| Windows adapters | `core/crates/adapter-windows` | One type per port, each returning "nothing could be observed" |
| Windows host | `apps/windows` | Wires the adapters to a poller, starts it without an opening and prints the evidence of each second as a line of JSON. It does not yet begin or conclude a session, so it produces no report |
| A user interface | | Not started |

Because every adapter answers honestly that it cannot see yet, the host already runs, and already tells the truth:

```sh
cargo run -p sapiens-windows
```

```json
{"apps":[],"notCovered":[{"what":"Network connections","detail":"Connections cannot be observed right now, so contact with AI services cannot be seen."},{"what":"Keyboard focus","detail":"Permission to read keyboard focus is missing, so focus moving to a panel or overlay goes unseen."},{"what":"Windows hidden from screen sharing","detail":"Permission was not given, so whether a window hides from screen sharing cannot be read."}],"originsWanted":[]}
```

A host that cannot see says so. It never reports a clean machine it did not look at. Keep that property as you go: an adapter that is half written should report less, not guess.

## The work, in the order the rules need it

| # | Port | File | What the rules get from it |
|---|---|---|---|
| 1 | `WindowSource` | `window_source.rs` | Which windows are on screen and which hide from capture: the centre of the serious finding |
| 2 | `ProcessSource` | `process_source.rs` | The naming rule for apps, processor use, and where an app comes from |
| 3 | `NetworkFeed` | `network_feed.rs` | Which app contacted which host: the "uses AI" half |
| 4 | `AudioSource` | `audio_source.rs` | Who is using the microphone |
| 5 | `FocusSource` | `focus_source.rs` | Which app the user is typing into |
| 6 | `InputSource` | `input_source.rs` | How much typing and clicking: counts only |
| 7 | `EnvironmentSource` | `environment_source.rs` | Displays, remote sessions, virtual machines |

With the first two written, the host already shows real apps and their hidden windows.

## Where to start for each port

These are leads, not decisions. Nobody has run them on a Windows machine for this project yet: confirm each against the documentation and on a real system before relying on it.

**1. Windows.** Enumerate top-level windows (`EnumWindows`), keep the ones that are visible and not cloaked by the desktop window manager, and read for each:

- the owning process (`GetWindowThreadProcessId`);
- its rectangle, and its opacity when it is a layered window;
- whether it is always on top (the `WS_EX_TOPMOST` extended style), which is this system's version of "not an ordinary window level";
- its display affinity (`GetWindowDisplayAffinity`). A window set to be excluded from capture is what "hidden from capture" means.

**2. Processes.** A snapshot of the process list gives each process its identifier, its parent and its image name; the full image path and the processor times come from a handle to the process. From those come processor use per app, the naming rule, and provenance: who signed the program (its Authenticode signature), where it runs from, and which app started it.

**3. Network.** This is the port with the most to decide. The rules need, for every new connection, the app that opened it and the name it asked for; the address alone is far less useful, because the list of AI services is a list of names. On Windows that calls for an observer with more privilege than an ordinary program has, and choosing it is an open design question for the port. Whatever is chosen must only observe: it never blocks a connection and never reads what is sent.

**4. Audio.** The audio sessions of the capture and render devices each name the process that owns them and say whether they are active. Status only: never open a device or touch the audio.

**5. Focus.** The foreground window and the process that owns it. A panel or overlay can take keys without becoming the foreground window, so check which window holds keyboard focus as well, and report the process that actually receives the input. Report nothing while the user is idle.

**6. Input.** Windows keeps no running totals of input events to read, so this adapter has to count them itself as they happen. Whatever mechanism is chosen, it must count and nothing else: no key codes, no text, no pointer positions leave the adapter.

**7. Environment.** The number of monitors and whether the desktop is duplicated onto another one; whether the session is a remote desktop session; whether Windows itself is running as a guest. Report that keyboard focus can be read only once the focus adapter really reads it, and that whether windows hide from capture can be read only once the window adapter really reads it.

## How to write one

1. **Replace the body, keep the shape.** Each adapter is a type with `new()` and one trait. Keep those, and the host does not change.
2. **Put Windows-only code behind `#[cfg(windows)]`** and keep the "nothing observed" answer for other systems. The workspace must still build and test on macOS and Linux, where most contributors and the checks run.
3. **Add the Windows bindings as a Windows-only dependency** in `adapter-windows/Cargo.toml`, and add the crate's name to the reviewed list in the [architecture test](../core/crates/sapiens-core/tests/architecture.rs), saying why in your pull request.
4. **Decide the app naming rule once**, in `process_source.rs`, and have every other adapter use it. A helper process must be given the name of the app it belongs to, or its evidence lands on the wrong row.
5. **Replace the matching test** in `adapter-windows/tests/honest_defaults.rs` with tests of the real reading.
6. **Run `sh scripts/check.sh core`.**

## What the ports expect

The traits are in [`sapiens-ports/src/driven`](../core/crates/sapiens-ports/src/driven/mod.rs). What each expects, and the points that are easy to get wrong:

- **Windows come front to back**, without the shell's own surfaces (the taskbar and the like).
- **"Hidden from capture" means the window excludes itself from screenshots and screen sharing.** Not minimised, not transparent, not off screen.
- **"Normal level" means not always-on-top.** Overlays and floating panels are not normal level.
- **Processor use is a percentage of one core**, since the previous call.
- **Input totals only ever grow.** The poller subtracts; a total that goes backwards counts as nothing new.
- **Audio is status only.** Never open a device.
- **Coverage has no default.** `NetworkFeed::is_network_visible` and every field of the `Environment` that `EnvironmentSource::facts` returns must be stated; there is no value to fall back on. Until a reading is written, answer with the value that reports a blind spot (connections not observable, keyboard focus not readable, whether windows hide from capture not readable), as the adapters do today.
- **`ProcessSource::reset` and one `NetworkFeed::drain` are called when a session starts**, so that processor time and connections from before the session are not counted in its first second.
- **The rules are not told which apps are installed applications and which are bare executables.** They report every app they follow each second, and a user interface decides which rows to show from what the host knows. The one fact about this they take is `Origin::is_part_of_the_operating_system`, which leaves quiet parts of the system out of the report. The Windows adapter says `false` (not known) until it reads it; the equivalent of the macOS rule would be a program signed by Microsoft as part of Windows, under the Windows folder, that is not an app people open.
- **An origin defaults to "not known".** Leave a field of `Origin` at its default when you cannot read it. The rules never hold "unknown" against an app, but they do act on "unsigned".
- **Every port is asked once a second from one thread**, so it must answer quickly. Cache what is slow.

## What must not go in an adapter

Nothing that judges. No thresholds, no lists of known names, no "this looks like an assistant". An adapter reports what the machine says; the rules, which are the same everywhere, decide what it means. If a Windows-specific fact seems to need a rule, it needs a new field on the snapshot instead, and a scenario to go with it.

## Proving it works

The rules are already proven by the [scenarios](scenarios.md), on every system. What a port has to prove is that its readings are right. The quickest check is to run the host on a real machine beside ordinary apps and compare what it prints with what is on screen, one port at a time.

## The user interface

`apps/windows` is a library with one function, `poller()`, and a small program that prints the evidence of each second. A user interface is built on that library and shows what `tick()` returns. It should not talk to the adapters or the rules directly, and it should show the blind-spot notes as prominently as the findings.
