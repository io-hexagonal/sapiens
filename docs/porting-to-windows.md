# Porting to Windows

The Windows port is written and has never been run. Its adapters read Windows through the Win32 interface and its host runs a session from the console, but all of it was written on a Mac: it is held to compile and to pass the lints for Windows, and nothing it reads has been compared with a real machine.

This page is for whoever runs it first. The same steps apply to any other system.

## What exists

| Piece | Where | State |
|---|---|---|
| The rules | `core/crates/sapiens-domain` | Done. Identical on every system. |
| The ports | `core/crates/sapiens-ports` | Done. This is the contract an adapter fulfils. |
| Windows adapters | `core/crates/adapter-windows` | Six of seven written, in `src/win32/`, behind `#[cfg(windows)]`. On any other system each answers "nothing could be observed", from `src/nothing_observed.rs` |
| Windows host | `apps/windows` | A console program: reads an invitation link, asks for agreement, runs the session, seals the report and saves it |
| A window, an installer, the `sapiens://` link | | Not started. The host is not opened by the link, and cannot attach the file to the email draft it opens |

## What each adapter reads, and what to check first

Every line here is a claim nobody has tested. Run the host beside ordinary apps and compare what the report and the "not covered" lines say with what is on screen, one port at a time.

| Port | File in `src/win32/` | How it reads | The first thing to check |
|---|---|---|---|
| `WindowSource` | `windows.rs` | `EnumWindows`, front to back, without the shell's own surfaces. On screen means visible, not minimised, not cloaked, and overlapping the virtual screen. "Hidden from capture" is a display affinity other than none (`GetWindowDisplayAffinity`). "Normal level" is not `WS_EX_TOPMOST` | That `GetWindowDisplayAffinity` answers for windows of other processes. The environment asks it about the shell's window and reports "cannot be read" when that fails, so a failure shows as a blind spot, not as a clean machine |
| `ProcessSource` | `processes.rs`, `version_info.rs`, `signature.rs`, `folders.rs` | A Toolhelp snapshot, then a handle to each process for its path and processor times. An app is named by the file description in its program's version information, or by the file's name without `.exe` | That helpers land on the row of their app, and that programs it cannot open (system processes) are simply absent |
| `AudioSource` | `audio.rs` | The audio sessions of every active capture and render device, by the process that owns each and whether it is active. Status only. **Which device each session is on is not written**: it answers with no microphone device, and the environment says they cannot be read | That an app using the microphone shows, and that system sounds do not |
| `CameraSource` | `camera_source.rs` | **Not written.** It answers with no camera, and the environment says cameras cannot be read, so the report lists them as not covered | That the cameras are listed with a hardware enumerator in their chain, before anything is claimed |
| `FocusSource` | `focus.rs` | The window that holds keyboard focus in the foreground thread, or the foreground window, with the seconds since the last input (`GetLastInputInfo`). No process is named when that reading fails | That typing into an overlay names the overlay's process |
| `InputSource` | `input.rs` | Raw input delivered to a window that only receives messages, on a thread of its own. It counts key presses, button presses and wheel turns, and reads nothing else from an event | That the counts rise while another app has focus, and that security software does not object |
| `EnvironmentSource` | `environment.rs` | The count of monitors, whether the display arrangement is a clone, and whether the firmware names a virtual machine | A second monitor, a mirrored one, and a virtual machine |
| `NetworkFeed` | `network_feed.rs` | **Not written.** It answers that connections cannot be observed | See below |

### What was decided, and may be wrong

- **Where a program comes from.** Its signature is the Authenticode signature in its own file, asked of `WinVerifyTrust` with no revocation check and no network retrieval, so that reading it sends nothing. A program of Windows itself, or one from the Store, is usually signed outside its file, so a missing signature there is reported as "not known" and never as "unsigned".
- **An unusual place** is anywhere outside the Windows folder and the folders apps are installed into (`Program Files`, `ProgramData`, and the user's `AppData`), or inside a folder named `Temp`.
- **A part of the operating system** is a program whose every running copy is inside the Windows folder. Nothing checks who signed it.
- **A name twin** is, on every system, a name carried by more than one installed copy ([Architecture](architecture.md#what-a-host-must-respect-in-what-it-sends)). This adapter cannot tell which programs belong to one copy, so it says a twin only when the same name runs from both a usual and an unusual place, and misses two copies that are both in usual places or both in unusual ones. Saying a twin for any two folders would call an app with helpers in several folders a twin of itself.
- **No icon is read**, so the report shows the plain mark for every app on Windows.
- **The host writes dates without a calendar library**, in `apps/windows/src/utc.rs`, because the report and the file's name need a date in UTC and nothing else. It counts each year from 1 March, so that the leap day is the last day of its year and never moves the months before it, and it counts days within an era of 400 years, after which the calendar repeats: 146,097 days. From March the lengths of the months repeat every five months (31, 30, 31, 30, 31: 153 days), which is what lets one division give the month. January and February are the last two months of a year counted that way, and are moved to the next year at the end.
- **The adapter calls Windows directly**, through the `windows` bindings, which declare the Win32 functions `unsafe`, so `src/win32/` is the one place in it where `unsafe` is allowed, and the compiler refuses it anywhere else in the adapter. What can be decided without a system call is outside that folder, in modules that are tested on every system. Each call sits in a small safe function with the reason it is sound written above it, as [Conventions](conventions.md#code) says, and the linter refuses a call with no reason. The reasons are of four kinds, and each is a claim about Win32 to check when the port is first run: a call that takes values and answers with one cannot go wrong; a call that writes is given a value, or a buffer with its length, that lives until the call returns; a handle that is gone makes the call answer an error and nothing worse; and a part of a union is read only after the record's own type field says which part Windows wrote.

### Connections

The rules need, for every new connection, the app that opened it and the name it asked for; the address alone is far less useful, because the list of AI services is a list of names. On Windows that calls for an observer with more privilege than an ordinary program has. One lead is the event tracing of the DNS client, which names the process and the name it asked for, and needs an elevated session. Choosing it is an open design question. Whatever is chosen must only observe: it never blocks a connection and never reads what is sent.

Until it exists, a session on Windows at either level reports connections as not covered, and an AI tool is found only by [its name](how-it-works.md#the-list).

## How to write one

1. **Keep the shape.** Each adapter is a type with `new()` and one trait, and passes the reading on to `machine`, which is `win32` on Windows and `nothing_observed` elsewhere. Keep those, and the host does not change.
2. **Put Windows-only code in `src/win32/`**, with every system call in a small safe function that carries its `// SAFETY:` reason, and keep the "nothing observed" answer for other systems. The workspace must still build and test on macOS and Linux, where most contributors and the checks run.
3. **Add the Windows bindings as a Windows-only dependency** in `adapter-windows/Cargo.toml`, and add the crate's name to the adapter's own reviewed list in the [architecture test](../core/crates/sapiens-core/tests/architecture.rs), saying why in your pull request.
4. **Decide the app naming rule once**, in `process_source.rs`, and have every other adapter use it. A helper process must be given the name of the app it belongs to, or its evidence lands on the wrong row.
5. **Put what can be decided without Windows in a module of its own**, as `program.rs` and `firmware.rs` are, so that its tests run on every system. `tests/nothing_observed_elsewhere.rs` holds the other systems to observing nothing.
6. **Run `sh scripts/check.sh core`.**

## What the ports expect

The traits are in [`sapiens-ports/src/driven`](../core/crates/sapiens-ports/src/driven/mod.rs). What each expects, and the points that are easy to get wrong:

- **Windows come front to back**, without the shell's own surfaces (the taskbar and the like).
- **"Hidden from capture" means the window excludes itself from screenshots and screen sharing.** Not minimised, not transparent, not off screen.
- **"Normal level" means not always-on-top.** Overlays and floating panels are not normal level.
- **Processor use is a percentage of one core**, since the previous call.
- **Input totals only ever grow.** The poller subtracts; a total that goes backwards counts as nothing new.
- **Audio is status only.** Never open a device.
- **Coverage has no default.** `NetworkFeed::is_network_visible` and every field of the `Environment` that `EnvironmentSource::facts` returns must be stated; there is no value to fall back on. Until a reading is written, answer with the value that reports a blind spot (connections not observable, keyboard focus not readable, whether windows hide from capture not readable), as `nothing_observed.rs` does on other systems and `network_feed.rs` does for connections. On Windows the adapter reads keyboard focus, and asks whether the display affinity of the shell's window can be read before it says that hiding from capture can be.
- **`ProcessSource::reset` and one `NetworkFeed::drain` are called when a session starts**, so that processor time and connections from before the session are not counted in its first second.
- **The rules are not told which apps are installed applications and which are bare executables.** They report every app they follow each second, and a user interface decides which rows to show from what the host knows. The one fact about this they take is `Origin::is_part_of_the_operating_system`, which leaves quiet parts of the system out of the report. The Windows adapter says it of a program whose every running copy is inside the Windows folder; the equivalent of the macOS rule would also ask that Microsoft signed it as part of Windows and that it is not an app people open.
- **An origin defaults to "not known".** Leave a field of `Origin` at its default when you cannot read it. The rules never hold "unknown" against an app, but they do act on "unsigned".
- **Every port is asked once a second from one thread**, so it must answer quickly. Cache what is slow.

## What must not go in an adapter

Nothing that judges. No thresholds, no lists of known names, no "this looks like an assistant". An adapter reports what the machine says; the rules, which are the same everywhere, decide what it means. If a Windows-specific fact seems to need a rule, it needs a new field on the snapshot instead, and a scenario to go with it.

## Proving it works

The rules are already proven by the [scenarios](scenarios.md), on every system. What a port has to prove is that its readings are right. The quickest check is to run the host on a real machine beside ordinary apps and compare what it prints with what is on screen, one port at a time.

## The user interface

`apps/windows` is a library and a small console program over it. The library has `poller()`, which wires the adapters; `session::run`, which begins a session, ticks once a second and concludes it; `sealed_report::seal`; and the wording, the file and the mail draft. A window is built on that library. It should not talk to the adapters or the rules directly, it should show the blind-spot notes and never the findings, which are for the interviewer alone, and it should say what the console says today in the same words.
