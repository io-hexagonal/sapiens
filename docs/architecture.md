# Architecture

Sapiens is built as a hexagon: the rules sit in the middle and know nothing about any operating system; everything that touches a machine is an adapter at the edge.

The reason is practical. The rules are the product, and they must give the same verdict for the same behaviour on every system. So they take values in and give values out, and each system contributes only the code that reads it.

## The picture

```mermaid
flowchart TB
    subgraph hosts[Hosts]
        MAC[macOS app<br/><i>Swift</i>]
        WIN[sapiens-windows<br/>Windows host · <i>composition root</i>]
    end

    CORE[sapiens-core<br/>the library a foreign host links · <i>composition root</i>]

    subgraph driving[Driving adapter]
        FFI[sapiens-ffi<br/>JSON over a C interface]
    end

    subgraph inner[The rules and what surrounds them: no operating system in here]
        APP[sapiens-application<br/>session · poller]
        PORTS[sapiens-ports<br/>driving port · driven ports]
        DOM[sapiens-domain<br/>the rules]
    end

    subgraph driven[Driven adapters]
        AW[adapter-windows]
        AR[adapter-replay<br/><i>tests</i>]
    end

    MAC -->|links| CORE
    CORE --> FFI
    CORE --> APP
    WIN --> APP
    WIN --> AW
    FFI --> PORTS
    FFI --> DOM
    APP --> PORTS
    APP --> DOM
    PORTS --> DOM
    AW --> PORTS
    AW --> DOM
    AR --> PORTS
    AR --> DOM
```

Arrows are dependencies. Everything points inward, and nothing in the middle points out.

A word on "core": in this project it means the Rust library a host links, and by extension the `core/` folder that holds it. The crate named `sapiens-core` is only the thin piece that assembles that library.

## The crates

| Crate | Role | Depends on |
|---|---|---|
| `sapiens-domain` | The rules. One second of observations in, a verdict per app out; at the end, the evidence of the whole session, which together with the invitation makes the report. Reads nothing. | nothing of ours |
| `sapiens-ports` | The two sides of the rules, as traits: what a host may ask (driving) and what the rules need from a machine (driven). | domain |
| `sapiens-application` | The session that runs the rules, and the poller that fills a snapshot from the driven ports. | domain, ports |
| `sapiens-ffi` | Driving adapter: a session as JSON over a C interface, for hosts not written in Rust. | domain, ports |
| `adapter-replay` | Driven adapter: plays a recorded session back through the ports. Used by tests. | domain, ports |
| `adapter-windows` | Driven adapter: Windows. [At its starting point](porting-to-windows.md). | domain, ports |
| `sapiens-core` | Composition root for foreign hosts: the static library the macOS app links. | application, ffi |
| `sapiens-windows` (in `apps/windows`) | Composition root for Windows: wires the Windows adapters to a poller. | application, adapter-windows |

This table is not a convention to remember. It is [a test](../core/crates/sapiens-core/tests/architecture.rs) that reads the dependencies from Cargo and fails when a crate reaches where it may not. [Conventions](conventions.md) says exactly what that test does and does not check.

## Inside the rules

`sapiens-domain` splits the judging by question, one module each:

| Module | Answers |
|---|---|
| `judge/sample` | What did each app do this second? |
| `judge/input` | Where did the user's input go? |
| `judge/history` | What has each app done all session? |
| `judge/usage` | How is the app being used? |
| `judge/reaction` | Does its activity follow the user's input? |
| `judge/family` | Which apps started which? |
| `judge/ai` | Does it look like AI tooling, and how sure are we? |
| `judge/blind_spots` | What could not be seen, right now and over the session? |
| `judge/timeline` | Which app had focus, and when? |
| `judge/conclusion` | What evidence did the whole session produce? |
| `signatures` | Which hosts are AI services, and which names are known tools? |

Beside the judging sit the types of [the two formats](formats.md), one per file: `invitation` (with `policy`, `observation_level`, `format_version` and `utc_timestamp`, each of which refuses a value the format does not allow), `invitation_link` and `base64url` for the link an invitation travels as, `session_opening` and `session_closing` for what a host says at the start and the end, `session_evidence` for what the judge saw over a session, and `session_report`, which is made from an opening, a closing and that evidence.

The judge knows nothing of invitations or policies: it reports evidence. The session in `sapiens-application` holds the opening it began with, and at the end has the report made under that opening's invitation.

The domain uses no JSON library, so it cannot turn a link into an invitation by itself: it supplies the two link forms and the base64url coding, and the JSON adapter (`sapiens-ffi`) joins them with the JSON step.

## The driven ports

What the rules need from a machine. Each is a small trait in [`sapiens-ports/src/driven`](../core/crates/sapiens-ports/src/driven/mod.rs).

| Port | Supplies |
|---|---|
| `WindowSource` | Windows on screen, front to back, without the system's own menu bar, dock or taskbar, and windows that hide from capture while off screen |
| `ProcessSource` | Processor use per app as a percentage of one core, which app a process belongs to, and where an app comes from. Reading where an app comes from may be slow the first time |
| `InputSource` | Running totals of keys, clicks and scrolls |
| `AudioSource` | Which apps are using the microphone and which are playing audio. On or off only: an adapter must not open the devices |
| `FocusSource` | The process the user is really interacting with, or nothing while the user is idle |
| `NetworkFeed` | New connections by app, and whether connections can be observed at all |
| `EnvironmentSource` | Displays, mirroring, virtual machine, whether keyboard focus can be read |

One rule binds them together: **an app has one name, and every adapter uses it.** Windows, connections, audio and processor use only add up if they land on the same app.

An adapter reads the machine and translates what it finds into the facts a port asks for (this window hides from capture; this program is unsigned). It makes no judgement about what those facts mean. That belongs to the rules.

## Two ways in

A host reaches the rules in one of two ways.

**A host written in Rust** implements the driven ports and hands them to a `Poller`. `begin()` starts a session, each `tick()` reads every port, builds the snapshot and returns the verdicts, and `conclude()` returns the report of the session. This is how the Windows host works.

**A host written in anything else** links `sapiens-core` and speaks JSON through the C functions in [`sapiens_core.h`](../core/crates/sapiens-core/include/sapiens_core.h). It builds the snapshot itself. This is how the macOS app works, from Swift.

```mermaid
sequenceDiagram
    participant Host
    participant Core as sapiens-core
    Host->>Core: begin {"invitation": … or null, "startedAt": …, "isRehearsal": …}
    Core-->>Host: {"session": …}
    loop once a second
        Host->>Core: observe {"snapshot": …, "context": …}
        Core-->>Host: {"report": {apps, notCovered, wantsOrigin}}
        opt wantsOrigin is not empty
            Host->>Core: learn {"origins": {"App": …}}
            Core-->>Host: {"report": …}
        end
    end
    Host->>Core: conclude {"endedAt": …, "endedBy": "schedule" or "candidate"}
    Core-->>Host: {"sessionReport": …}
```

| C function | Request | Reply |
|---|---|---|
| `sapiens_session_new` | none | A session, to pass to the functions below |
| `sapiens_session_begin` | `{"invitation": Invitation or null, "startedAt": time, "isRehearsal": bool}` | `{"session": …}`, the request as it was accepted |
| `sapiens_session_observe` | `{"snapshot": SecondSnapshot, "context": SessionContext}` | `{"report": Report}` |
| `sapiens_session_learn` | `{"origins": {"App name": Provenance}}` | `{"report": Report}` |
| `sapiens_session_conclude` | `{"endedAt": time, "endedBy": "schedule" or "candidate"}` | `{"sessionReport": …}`, [the report](formats.md#the-report) |
| `sapiens_invitation_from_link` | `{"link": "sapiens://invite/…" or "https://…/join/#…"}` | `{"invitation": Invitation}` |
| any of the five that take a request, on failure | | `{"error": "what went wrong"}` |
| `sapiens_session_reset` | a session | None. The session forgets its history and its opening |
| `sapiens_session_free` | a session | None. The session is released |
| `sapiens_string_free` | a reply | None. The reply is released |
| `sapiens_core_version` | none | The version of the rules, as a static string |

A request is passed as two arguments, `request_utf8_json` and `request_byte_count`: the JSON as UTF-8 and its length in bytes. A time is UTC in ISO 8601 with a `Z`, as in [the formats](formats.md). Reading an invitation from its link needs no session.

Properties of the protocol worth knowing:

- **Unknown fields are refused.** A misspelt field name is an error, not a silent "nothing seen".
- **`learn` does not move time.** Only `observe` adds a second, so asking again never counts anything twice.
- **The core does not read a clock.** The host says when the session started and ended; the core counts the seconds it was shown.
- **`begin` forgets the session before it, and `conclude` ends the session.** A session that is not a rehearsal needs an invitation. Concluding a session that was not begun is an error, and so is concluding while `wantsOrigin` is not empty: the host answers with `learn` and concludes again. After `conclude` the core keeps nothing of the session.
- **Observing without `begin` still gives verdicts**, as it did before sessions had a beginning. Such a session cannot be concluded.
- **Nothing unwinds into the host.** A failure inside the rules becomes an `{"error": …}` reply, and the session refuses further calls until `sapiens_session_reset` is called on it. This depends on the library being built with unwinding panics, which the workspace sets explicitly.

And of the C interface:

- **A session from `sapiens_session_new` is released with `sapiens_session_free`, exactly once.**
- **`sapiens_session_reset` forgets everything the session held**: its history and the opening it began with. It is also what clears the state left by an earlier failed call.
- **Every reply belongs to the caller**, who releases it with `sapiens_string_free`. The version string is the one exception: it is static and must not be freed.
- **A null session or request is answered with an error reply**, never a crash. Freeing a null pointer does nothing.
- **A request is bytes and a count of them.** It need not end in a zero byte.
- **One session is used from one thread at a time.**

The field names on the wire are the camelCase names of the types in `sapiens-domain`.

### What a host must respect in what it sends

The types say which fields exist. These facts about their values are not in the types, and the rules depend on them.

In a snapshot ([`SecondSnapshot`](../core/crates/sapiens-domain/src/snapshot.rs)):

- **`cpuByApp` is a percentage of one core**, so an app that keeps two cores busy is at 200.
- **`windows` are listed front to back**, without the system's own menu bar, dock or taskbar.
- **A window's `alpha` runs from 0, fully transparent, to 1, solid.**
- **`offScreenHiddenApps` has one entry per window**, not per app: an app with two such windows is named twice.
- **A connection burst's `hosts` holds only the destinations that had a name or an address.** `count` is every new connection, so it can be larger than the number of hosts.

In an origin ([`Provenance`](../core/crates/sapiens-domain/src/provenance.rs)):

- **`location` is shortened for display.** The rules show it and do not interpret it.
- **`launcher` is set only when the app that started this one is known and is a different app.**
- **A `signature` of `unknown` says nothing either way** and is never held against an app. It is the value to send when the signature could not be read, for instance because the program has quit.

And in the reply to `observe` and `learn`:

- **`isUserFacing` means the app had a window, focus or audio** (playing or using the microphone) in the last minute.
- **An app can leave the list.** One that has been quiet for two minutes and never did anything that bears on an AI finding is forgotten, and counted afresh if it returns. Its seconds are kept for the report of the session. [How it works](how-it-works.md#what-the-rules-remember) has the rule.

### What the tests hold the two ways to

Every [recorded scenario](scenarios.md) is begun, run and concluded through the driven ports and through the C interface, and the two must give identical verdicts and an identical report of the session. The macOS app's tests run the same scenarios through its Swift bridge (`CoreSession`).

What they do not cover: the code in the macOS app that reads the Mac and fills the snapshot. That part has no automated test.

## The macOS app

```
apps/macos/Sapiens/
  App/        the entry point, and the engine that starts and stops a session
  Core/       the bridge to the Rust core: one call and its reply, the JSON types, the session wrapper, reading an invitation link
  System/     readings of the Mac (windows, processes, input, focus, permissions, …)
  Observing/  the collectors, and the monitor that asks the core once a second
  Storage/    the session record and its types
  Support/    small helpers
  UI/         SwiftUI views
```

`Observing/EvidenceMonitor.swift` is the macOS counterpart of the Rust poller: once a second it gathers a snapshot, calls the core and publishes the report to the views. It is given its session by `App/SessionEngine.swift`, which owns it for as long as the app runs and resets it each time a session starts, as a Rust host gives the `Poller` its session.

`Core/` is split by what a caller needs: `CoreCall.swift` makes one call to the core and reads its reply or its refusal, `CoreSession.swift` wraps a session, `CoreTypes.swift` mirrors the JSON types, `Invitation+Link.swift` reads an invitation from its link, `CoreVersion.swift` gives the version of the rules, and `ExpressibleInJSON.swift` says which numbers can be sent at all (a size or a processor reading that is not finite is left out of the snapshot).

The intended direction of use between these folders:

| Folder | May use |
|---|---|
| `UI` | what `App` and `Observing` publish, and `Storage` for reading |
| `App` | everything, to wire it together |
| `Observing` | `System`, `Core`, `Storage`, `Support` |
| `Core` | nothing else in the app |
| `System` | `Core` (for the types it fills in), `Support` |
| `Storage` | `Support` |

### How the Mac is read

Three readings in `System/` rest on decisions that are worth knowing before changing them.

**Which app the user is in.** Asking macOS for the frontmost application is not enough: menu bar apps, floating panels, launchers and overlays take clicks and typing without ever becoming frontmost. So `FocusResolver` watches three signals, and the most recent one wins: the frontmost app changed, a mouse click landed on a window (whoever owns it), or keyboard focus moved to another process (which needs the Accessibility permission). A signal is dropped once it stops being true; a click counts for as long as the clicked window stays on screen. Only the app is identified, by name: no window title is read. Clicks on the menu bar and the Dock are ignored, because clicking them is not using the process that draws them.

**One name per app.** Windows, connections, audio and processor time are read through different system interfaces, and they must land on the same row. `AppIdentity` is the one rule every reading uses: a process is named after the outermost `.app` in its path, so a helper process counts as its parent app, and a program outside any app bundle is named after its executable. There are two special cases. The WebKit helper processes are shared by Safari and every other WebKit app, so they are grouped under one name of their own ([Limitations](limitations.md#how-the-macos-app-reads-things)). And because a file name can spell the same letters in two Unicode forms, composed or not, every name is put into the composed form, so that a name is the same text everywhere it is compared.

**Who owns a connection.** The network extension is sandboxed and cannot read programs installed outside `/Applications` and the system folders, so the signing identifier and location it reports can be empty. It always reports the process id, and the app, which is not sandboxed, looks the location up from that. The extension reports only to the app that has registered with it, which the app does when a session starts, and it disconnects when the session ends; connections seen while no app is registered are dropped, not stored. It accepts a connection only from the Sapiens app signed by the same team as the extension itself.

### Where the macOS app does not match this yet

Only the evidence path runs through the core, and the Swift side is not held to the table above by any check. The known gaps, so nobody is surprised by them:

- **Views reach past what they are given.** The Live screen reads idle time, audio state, the camera and the display count directly.
- **Some readings of the Mac live in `Observing/`.** Audio and camera state are read by a collector, and the evidence monitor takes its focus and network inputs from the collectors that write the session record.
- **Collectors are also what the views observe**, which is what lets views reach through them.
- **The session record is not behind a port.** The timeline, the input counts and the device and network logs are written straight to the store by the collectors, and the store's collections can be changed by anything. This part predates the core.
- **The macOS app does not begin or conclude a session through the core yet.** `CoreSession` can do both, and the tests do, but the app only resets the session and observes, so it holds no invitation and produces no report of the session.
- **The macOS app assembles the snapshot itself**, in Swift, parallel to what the Rust poller does for a Rust host.
- **The wire format is fixed on the domain's own types.** The domain uses no JSON library, but the attributes that set the field names and refuse unknown fields sit on its types.
