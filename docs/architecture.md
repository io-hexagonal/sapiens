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
    WIN --> FFI
    WIN --> DOM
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
| `sapiens-domain` | The rules. One second of observations in, the evidence for every app that second out; at the end, the evidence of the whole session, which together with the invitation makes the report. Reads nothing. | nothing of ours |
| `sapiens-ports` | The two sides of the rules, as traits: what a host may ask (driving) and what the rules need from a machine (driven). | domain |
| `sapiens-application` | The session that runs the rules, and the poller that fills a snapshot from the driven ports. | domain, ports |
| `sapiens-ffi` | Driving adapter: a session as JSON over a C interface, for hosts not written in Rust. It holds every JSON step, so a Rust host takes two of them from it: reading an invitation link and writing the report document. | domain, ports |
| `adapter-replay` | Driven adapter: plays a recorded session back through the ports. Used by tests. It also holds the format of a [scenario](scenarios.md) and the code that checks the evidence of the last second and the report of the session against what the scenario expects, which the two Rust ways of running a scenario share. | domain, ports |
| `adapter-windows` | Driven adapter: Windows. Reads windows, processes, audio, focus, input and the machine through the Win32 interface; [not yet run on Windows](porting-to-windows.md), and connections are not read. | domain, ports |
| `sapiens-core` | Composition root for foreign hosts: the static library the macOS app links. It is also built as an ordinary Rust library, so that its tests call the same functions a foreign host does. | application, ffi |
| `sapiens-windows` (in `apps/windows`) | Composition root for Windows: wires the Windows adapters to a poller, runs a session under an invitation from the console, seals its report and saves it. | domain, application, ffi, adapter-windows |

This table is not a convention to remember. It is [a test](../core/crates/sapiens-core/tests/architecture.rs) that reads the dependencies from Cargo and fails when a crate reaches where it may not. [Conventions](conventions.md) says exactly what that test does and does not check.

## Inside the rules

`sapiens-domain` splits the judging by question, one module each:

| Module | Answers |
|---|---|
| `judge/sample` | What did each app do this second? |
| `judge/input` | Where did the user's input go? |
| `judge/history` | What has each app done all session? |
| `judge/followed_app` | What is held about one app the rules follow: its history, and what was learnt of where it comes from? |
| `judge/usage` | How is the app being used? |
| `judge/standing` | How does an app stand after this second: its use, the reason, its flags and its surfaces? |
| `judge/reaction` | Does its activity follow the user's input? |
| `judge/family` | Which apps started which? |
| `judge/ai` | Does it look like AI tooling, and how sure are we? |
| `judge/coverage` | What could not be seen, right now and over the session? |
| `judge/devices` | Which camera and microphone devices were in use, does a program provide them, for how long, and what level do they reach together? |
| `judge/timeline` | Which app had focus, and when? |
| `judge/conclusion` | What evidence did the whole session produce? |
| `listed` | The lists of names, one file for each: `ai_tools` (which destinations are AI services, and which names are known tools?) and `face_and_voice_programs` (which names are programs made to change a face or a voice?). A list of names lives here and nowhere else. |

Beside the judging sit the types of [the two formats](formats.md), one per file: `invitation` (with `policy`, `observation_level`, `format_version`, `utc_timestamp`, `logo`, `email_address` and `report_key`, each of which refuses a value the format does not allow, `small_image`, the check of a small image written as a `data:` URL that the logo and an app's `icon` are held to, and `base64`, which reads its standard base64), `invitation_link` and `base64url` for the link an invitation travels as, `evidence_line` for one line of evidence, `session_opening` and `session_closing` for what a host says at the start and the end, `report_writer` for the version and build a host states of itself at the end, `session_evidence` for what the judge saw over a session, and `session_report`, which is made from an opening, a closing and that evidence.

The judge knows nothing of invitations or policies: it reports evidence. The session in `sapiens-application` holds the opening it began with, and at the end has the report made under that opening's invitation.

The domain uses no JSON library, so it cannot turn a link into an invitation by itself: it supplies the two link forms and the base64url coding, and the JSON adapter (`sapiens-ffi`) joins them with the JSON step.

## The driven ports

What the rules need from a machine. Each is a small trait in [`sapiens-ports/src/driven`](../core/crates/sapiens-ports/src/driven/mod.rs).

| Port | Supplies |
|---|---|
| `WindowSource` | Windows on screen, front to back, without the system's own menu bar, dock or taskbar, and windows that hide from capture while off screen |
| `ProcessSource` | Processor use per app as a percentage of one core, which app a process belongs to, and where an app comes from, including whether it is a part of the operating system. Reading where an app comes from may be slow the first time, so an adapter keeps what it has read for each program. `reset` is called when a session starts, so that the first second counts only processor time used after it |
| `InputSource` | Running totals of keys, clicks and scrolls |
| `AudioSource` | Which apps are using the microphone and which are playing audio, and the sound input devices each listening app has, with the kind each declares and who provides it. An adapter must not open the devices |
| `CameraSource` | The cameras there are, with the kind each declares, who provides it and whether it is in use. An adapter must not open one |
| `FocusSource` | The process the user is really interacting with, and how many whole seconds ago the last input from the keyboard or the mouse was. The adapter names the process however long ago that was; the rules decide when nobody is there |
| `NetworkFeed` | New connections by app since the last time it was asked, and whether connections can be observed at all. It is drained once when a session starts, so that connections opened before the session are not counted in it |
| `EnvironmentSource` | Displays, mirroring, virtual machine, whether keyboard focus can be read, whether it can be read which windows hide from capture, and whether microphone devices and cameras can be read |

One rule binds them together: **an app has one name, and every adapter uses it.** Windows, connections, audio and processor use only add up if they land on the same app.

An adapter reads the machine and translates what it finds into the facts a port asks for (this window hides from capture; this program is unsigned). It makes no judgement about what those facts mean. That belongs to the rules.

## Two ways in

A host reaches the rules in one of two ways.

**A host written in Rust** implements the driven ports and hands them to a `Poller`. `begin()` begins a session under its opening and takes the starting readings, each `tick()` reads every port, builds the snapshot and returns the evidence of that second, and `conclude()` returns the report of the session. There is no other way to start: a session that was not begun cannot be concluded. This is how the Windows host works. A Rust host uses the JSON adapter (`sapiens-ffi`) for the two steps that are JSON and nothing else: `invitation_from_link` reads an invitation from a link, and `session_report_document` writes the concluded report as the document a host seals and saves, the same bytes the reply to `sapiens_session_conclude` holds. It writes no JSON of its own and does not drive a session through the adapter's JSON functions.

**A host written in anything else** links `sapiens-core` and speaks JSON through the C functions in [`sapiens_core.h`](../core/crates/sapiens-core/include/sapiens_core.h). It builds the snapshot itself. This is how the macOS app works, from Swift.

```mermaid
sequenceDiagram
    participant Host
    participant Core as sapiens-core
    Host->>Core: begin {"invitation": … or null, "startedAt": …, "isRehearsal": …}
    Core-->>Host: {"opening": …}
    loop once a second
        Host->>Core: observe {"snapshot": …, "environment": …}
        Core-->>Host: {"evidenceThisSecond": {apps, notCovered, originsWanted}}
        opt originsWanted is not empty
            Host->>Core: learn {"origins": {"App": …}}
            Core-->>Host: {"evidenceThisSecond": …}
        end
    end
    Host->>Core: conclude {"endedAt": …, "endedBy": "schedule" or "candidate", "writtenBy": {"version": …, "build": …}}
    Core-->>Host: the report itself
```

| C function | Request | Reply |
|---|---|---|
| `sapiens_session_new` | none | A session, to pass to the functions below |
| `sapiens_session_begin` | `{"invitation": Invitation or null, "startedAt": time, "isRehearsal": bool}` | `{"opening": SessionOpening}`, the request as it was accepted |
| `sapiens_session_observe` | `{"snapshot": SecondSnapshot, "environment": Environment}` | `{"evidenceThisSecond": EvidenceThisSecond}` |
| `sapiens_session_learn` | `{"origins": {"App name": Origin}}` | `{"evidenceThisSecond": EvidenceThisSecond}` |
| `sapiens_session_conclude` | `{"endedAt": time, "endedBy": "schedule" or "candidate", "writtenBy": {"version": text, "build": text}}` | [The report](formats.md#the-report) itself, with nothing around it: the reply is the document a host saves |
| `sapiens_invitation_from_link` | `{"link": "sapiens://invite/…" or "https://…/join/#…"}` | `{"invitation": Invitation}`, or `{"refusal": {"reason": …, "problems": […]}}` when the link carries no invitation it can read, for [the reasons the site gives](formats.md#as-a-link) |
| `sapiens_not_covered_by_the_machine` | `{"environment": Environment}` | `{"notCovered": [BlindSpot]}`: what the machine itself will leave out of view in a session (more displays, mirroring, a virtual machine), in the words a session uses for them while they last. Keyboard focus, whether windows hide from capture, and the network are left out, because a host asks for them separately before a session |
| any of the six that take a request, on failure | | `{"error": "what went wrong"}` |
| `sapiens_session_restart_rules` | a session | None. The session keeps the opening it began with and starts its rules afresh; the report then says how far into the session they restarted, and covers only the seconds after |
| `sapiens_session_free` | a session | None. The session is released |
| `sapiens_string_free` | a reply | None. The reply is released |
| `sapiens_core_version` | none | The version of the rules, as a static string |

A request is passed as two arguments, `request_utf8_json` and `request_byte_count`: the JSON as UTF-8 and its length in bytes. A time is UTC in ISO 8601 with a `Z`, as in [the formats](formats.md). Reading an invitation from its link needs no session, and neither does asking what the machine will leave uncovered.

Properties of the protocol worth knowing:

- **Unknown fields are refused.** A misspelt field name is an error, not a silent "nothing seen".
- **What was in view is always stated.** `observe` refuses a request that leaves out `environment`, any of its seven fields, or the snapshot's `isNetworkVisible`. The other fields of a snapshot may be left out and then mean "nothing seen"; a coverage fact left out would mean "everything was in view", and the core does not assume that for a host.
- **The reply to `conclude` is the report, byte for byte.** A host keeps the reply as it arrived and does not write the report again: it saves those bytes for a rehearsal, which the core writes with no finding in them, and [seals](formats.md#the-sealed-report) exactly those bytes for a session, so what the interviewer opens is what the core wrote. A refusal is still `{"error": …}`: a report has no field named `error`, and a reader of reports refuses a document with one.
- **`learn` does not move time.** Only `observe` adds a second, so asking again never counts anything twice.
- **The core does not read a clock.** The host says when the session started and ended; the core counts the seconds it was shown.
- **The host says which Sapiens it is.** `writtenBy` in the conclude request is the host's own version and build, which the core holds to [the format](formats.md#which-sapiens-wrote-it) and writes into the report as stated. The core cannot check it, and the report presents it as a statement. The macOS app reads its own from its bundle in `System/ThisBuild.swift`.
- **`begin` forgets the session before it, and `conclude` ends the session.** A session that is not a rehearsal needs an invitation. Concluding a session that was not begun is an error, and so is concluding while `originsWanted` is not empty: the host answers with `learn` and concludes again. After `conclude` the core keeps nothing of the session.
- **Observing without `begin` still gives the evidence of each second**, as it did before sessions had a beginning. Such a session cannot be concluded.
- **Nothing unwinds into the host.** A failure inside the rules becomes an `{"error": …}` reply, and the session refuses further calls until `sapiens_session_restart_rules` is called on it. A host that wants the session's report restarts the rules: the session goes on under its opening, and the report says what was lost. This depends on the library being built with unwinding panics, which the workspace sets explicitly.

And of the C interface:

- **A session from `sapiens_session_new` is released with `sapiens_session_free`, exactly once.**
- **`sapiens_session_restart_rules` forgets what the rules saw and keeps the opening.** It also clears the state left by an earlier failed call, so a session can still be concluded after one.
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
- **`focusedApp` is the app with keyboard focus however long the user has been away, and `secondsSinceTheLastInput` is the whole seconds since the last input of any kind**, movement of the mouse included, which `input` does not count. The rules hold the threshold: from 120 seconds without input no app has focus, so the timeline and the usage stop there on every system. A host holds no such number. A host that leaves the field out says 0.
- **`appsOfOffScreenWindowsHiddenFromCapture` names the app of each window that hides from capture while off screen**, once per window, so an app with two such windows is named twice.
- **A connection burst's `destinations` holds only the destinations that had a name or an address.** `count` is every new connection, so it can be larger than the number of destinations.
- **`microphoneApps` are the apps using the microphone, and `playingApps` those with audio output running.** On or off only; nothing says that sound was kept.
- **`soundInputs` holds one entry for each sound input an app that uses the microphone has, and `cameras` one for each camera there is.** Each says the kind the device declares (`builtIn`, `external`, `phone`, `software` for one a program provides, `combined`, `unknown`), its `provider` (`identifier`, `maker`, and `isPartOfTheOperatingSystem`) or none when that could not be read. A sound input also says `isAlsoASoundOutputOfTheApp`: whether the app, while it plays, has the same device among its sound outputs, which is what an app that cancels echo leaves in its input list. The name of a device is not a field, and a host does not read it: it can hold a person's name, and the rules write none. A camera says `isInUse`, which has no default: `true`, `false`, or `null` when the host could not read it or has not seen that reading tell the truth for such a camera. The rules never state a camera with `null` as in use. A host translates what the system says into these and decides nothing: [the rules derive](how-it-works.md#camera-and-microphone-devices) whether a program provides a device. A combined device is sent as its parts; one that cannot be told into parts is sent as `combined`, which the rules take as not known. A `provider` says `isPartOfTheOperatingSystem` only when the host has shown it, and `false` when it cannot tell. A host never opens a camera or a microphone to read any of this.
- **`isNetworkVisible` is whether connections could be observed this second.** It has no default: a host that cannot observe connections says `false`, and the rules report it as not covered.

In an environment ([`Environment`](../core/crates/sapiens-domain/src/snapshot.rs)), which is a reading of the machine sent with every `observe`, not a fact about the session:

- **All seven fields are required**: `canReadKeyboardFocus`, `canReadWhetherWindowsHideFromCapture`, `canReadSoundInputs`, `canReadCameras`, `displayCount`, `isMirrored` and `isVirtualMachine`. A host that cannot read one says the value that reports a blind spot, as `adapter-windows` does for keyboard focus and for whether windows hide from capture on every system that is not Windows, where it reads nothing.
- **`canReadSoundInputs` and `canReadCameras` are whether the host could read, this second, each app's sound inputs and the cameras.** When one is `false`, the rules ignore that list for the second, the report lists it as not covered with how long, and that no camera was in use is not said. A host that has no reading yet says `false` for both, as `adapter-windows` does, and so does the macOS app wherever [its reading](#how-the-mac-is-read) was not seen to work.
- **`canReadWhetherWindowsHideFromCapture` is whether the host could tell, this second, which windows hide from capture.** When it is `false`, the rules ignore every window's `isHiddenFromCapture` and every entry of `appsOfOffScreenWindowsHiddenFromCapture` that second, so a window said to hide is counted as an ordinary window and is never evidence, and the report lists "Windows hidden from screen sharing" as not covered, with how long. A host sends `false` whenever the system may answer for windows it cannot read: macOS says every window of another app hides from capture to a process without the Screen Recording permission.

In an origin ([`Origin`](../core/crates/sapiens-domain/src/origin.rs)):

- **`location` is shortened for display.** The rules show it and do not interpret it.
- **`launcher` is set only when the app that started this one is known and is a different app.**
- **A `signature` of `unknown` says nothing either way** and is never held against an app. It is the value to send when the signature could not be read, for instance because the program has quit.
- **`icon` is the app's own icon, or nothing.** A host reads it only for the app bundle the app's programs belong to and sends nothing for a program outside any bundle, never an image of its own choosing. It is held to [the report's rule for an icon](formats.md#the-icon), and the core copies it into the report only for an app with a finding.
- **`isInUnusualPlace` is whether the program the origin describes ran from outside the folders apps are installed into on that system.** Which folders those are is knowledge of the system, so the list is the adapter's translation and the rules hold none, as with `isPartOfTheOperatingSystem`. On macOS they are `/Applications/`, `/System/`, `/Library/`, `/usr/`, `/opt/`, `/bin/`, `/sbin/` and any folder named `Applications`. On Windows they are the Windows folder and the folders apps are installed into, and a folder named `Temp` is unusual wherever it is ([Porting to Windows](porting-to-windows.md#what-was-decided-and-may-be-wrong)). When programs under the app's name ran from several places, the origin describes the one whose location sorts first. A host sends `false` when it cannot tell.
- **`hasNameTwin` is whether the app's name was carried by programs that are not one installed copy of it**: a second copy of the app, or another program under the same name. Programs that belong to one copy, such as its helpers, never make a twin, however many folders they are in. That is the one meaning on every system. How a host tells one copy from two is its translation: on macOS a copy is an app bundle, so a twin is more than one bundle under the name. Windows has no bundle to go by, and [reads it more narrowly](#where-the-windows-host-does-not-match-this-yet). A host sends `false` when it cannot tell, so a twin that is said is one the host is sure of.
- **`isPartOfTheOperatingSystem` is whether every program the host knows by this app's name is a component of the operating system itself**, as opposed to an app a person opens. A host sends `false` when it cannot tell, so "not known" lists an app just as "not a part" does. The macOS rule is [below](#how-the-mac-is-read).

And in the reply to `observe` and `learn`:

- **`usage` is how the app is being used now**, judged over the last minute, and `secondsByUsage` is the time it has spent in each kind of use since it was first seen. `surfaces` are the six things an app can be active on, each with `isActive` and a detail.
- **`originsWanted` names the apps whose origin the rules want.** They ask about every app once, when they begin to follow it, and once more when it first does something that bears on an AI finding, so that a finding rests on an origin read at that point. An answer about an app the rules do not follow is ignored.
- **`finding` is the AI finding, or `null`.** While `originsWanted` is not empty every `finding` is `null`: the rules give none until they know where those apps come from.
- **`isUserFacing` means the app had a window, focus or audio** (playing or using the microphone) in the last minute.
- **The evidence of each second lists every app the rules follow.** Whether a row is shown is the host's choice, made from facts the host already holds. The macOS app shows the candidate no app at all; the interviewer reads the apps on the site's report page. The report of a session is the one place the rules leave apps out: parts of the operating system that were never in active or passive use and did nothing that bears on a finding are counted there, not listed ([How it works](how-it-works.md#the-session-and-its-report)).
- **An app can leave the list.** One that has been quiet for two minutes and never did anything that bears on an AI finding is forgotten, and counted afresh if it returns. Its seconds are kept for the report of the session. [How it works](how-it-works.md#what-the-rules-remember) has the rule.

### What the tests hold the two ways to

Every [recorded scenario](scenarios.md) is begun, run and concluded through the driven ports and through the C interface, and the two must give identical evidence for the last second and an identical report of the session, down to the bytes the C interface answers `conclude` with. The macOS app's tests run the same scenarios through its Swift bridge (`CoreSession`).

What they do not cover: the code in the macOS app that reads the Mac and fills the snapshot. That part has no automated test, beyond the pure rules it is split into.

## The macOS app

```
apps/macos/Sapiens/
  App/        the entry point and its delegate, the objects the app runs on, the engine that begins and concludes a session, the question asked before a session ends, the states a session moves through and the screen each one shows, opening the window, the app's actions on Finder, the site, saving and the mail draft, the link that carries a sealed report to the site's report page and the mail that carries the link or the file, the link that opens the unsealed report on that page (in a Debug build only), and removing Sapiens from the Mac
  Core/       the bridge to the Rust core: one call and its reply, the JSON types, the session wrapper, reading an invitation link
  Sealing/    the report key of an invitation, and the report sealed to it, with CryptoKit
  System/     readings of the Mac (windows, processes, input, focus, audio, camera and microphone devices, permissions, where the app is, the icon of an app bundle, …), setting up the network observer and taking it off the Mac, the System Settings panes the app opens, and opening a draft in the candidate's mail app
  Observing/  the collectors of focus and connections, the registration with the network extension and the probe that only looks for a first connection, the monitor that asks the core once a second, what an engine needs of an observation and the Mac's implementation of it, and what getting ready has found
  Storage/    the report files, the invitation held between launches, and deleting the record earlier versions kept
  Wording/    the words and order the screens show, made from the values the other folders publish
  Support/    small helpers
  UI/         SwiftUI views: Design/ holds every colour, typeface, size and the glass; Components/ the pieces screens are made of; Screens/ one file per screen; MenuBar/ the menu bar's glyph and panel
  Preview Content/  fixtures for previews and for rendering the screens, built only for debugging
```

The window shows one screen at a time. `App/Screen.swift` decides which, from the engine's state and failure, as a pure function with tests; `UI/Screens/SessionWindow.swift` shows that screen and does nothing else. The screen of a report is handed `App/ReportTheCandidateSees.swift`: the invitation, the session's summary and what was not covered, and nothing else, so no view holds the finding of an app or the level of the camera and microphone part. The whole report stays with the engine, which seals and saves it and, in a debug build only, hands its bytes to "Read it as the interviewer". Each screen lays out the plain values it is given and calls the engine's actions; its words come from `Wording/`, or are written in the screen when only that screen says them. `App/AppDelegate.swift` receives invitation links, keeps the app open when the window closes, and asks `App/WindowRequests.swift` to bring the window forward. While a session runs it asks before quitting ends it, through `App/SessionEndAsking.swift`, which the window and the menu bar ask too; when the Mac logs out or shuts down it ends the session at once and never holds the Mac up. It also gives the Dock its menu.

Getting ready is read by `Observing/Readiness.swift`, once a second and whenever the app comes forward, the displays change or the filter's configuration changes, for as long as its screen is shown: Accessibility, Screen & System Audio Recording, the conditions of the machine the core would note (asked of the core, so they are in its words), where the app is, and the network observer. For the sound inputs and the cameras it asks only whether each list can be read (`CamerasAndSoundInputs.whatCanBeReadWithoutReadingAnyDevice`), and reads no device: reading every one is the work of a session's second. `System/NetworkExtensionSetup.swift` asks macOS for the extension's properties and the filter's configuration, activates the extension and turns the filter on, and writes down what the system answered as `System/NetworkExtensionFacts.swift`; `Observing/NetworkObserverState.swift` turns those facts into the one state the checklist shows, as a pure function with tests. Asking for the extension's properties, rather than remembering what the app asked for, is what keeps the state right after a relaunch while macOS still waits for the candidate's approval.

`Observing/EvidenceMonitor.swift` is the macOS counterpart of the Rust poller: once a second it gathers a snapshot and calls the core, which keeps the evidence for the report. Of each second it publishes only what is not covered right now, and what was not covered in the first second, as `Observing/LiveCoverage.swift`: the candidate is shown the session's state and its coverage, never which apps were seen or what was found, because showing a candidate live what counts would teach them how to avoid it. The interviewer reads the findings, in the report on the site. `App/AppObjects.swift` creates the one `CoreSession` and gives it to the Mac's observation (`Observing/MacObservation.swift`), which makes the monitor, and to `App/SessionEngine.swift`. The engine begins the session through the core when the candidate starts it, with the invitation and the start time, and concludes it when the candidate ends it or the invitation's minutes run out. It then hands what is saved to `Storage/ReportFiles.swift`, which writes it to a file unchanged: for a rehearsal the bytes the core answered with, and for a session those bytes sealed.

`Sealing/SealedReport.swift` seals the report of a session to the invitation's `reportKey`, as [Formats](formats.md#the-sealed-report) says, with CryptoKit and Foundation's compression and nothing else. The app holds no reading key and has no code that opens a sealed report; its tests open what it seals with an opener of their own, against [the shared cases](formats.md#the-shared-cases). The engine seals a report once and saves it: saving again or elsewhere writes the same sealed bytes, and no file of a session holds the report unsealed. `Sealing/ReportKey.swift` has CryptoKit read the key when an invitation link arrives, and `Core/Invitation+Link.swift` refuses the invitation as `invalid` when it is no point on the curve, so a session never ends with a report that cannot be sealed.

"Send the report" asks the engine for the saved file, which the engine writes again from the sealed bytes it still holds when the file is no longer where it was, and makes `App/ReportMail.swift`: addressed to the invitation's `interviewerEmail`, with the file attached and the address of the site's report page, in the words of `Wording/ReportMailWording.swift`. It never carries the report as a link ([Formats](formats.md#as-a-file-in-a-mail-draft)). `System/MailDraft.swift` opens it as a draft through the system's mail composing service (`NSSharingService`, `composeEmail`), and the candidate sends it. What came of that is an `App/ReportSending.swift`: the report screen says that the draft opened and is sent when the candidate presses Send, or that no draft could be opened, and in every case gives the address and the saved file to send by hand. A rehearsal has no such action.

`Core/` is split by what a caller needs: `CoreCall.swift` makes one call to the core and reads its reply or its refusal, `CoreSession.swift` wraps a session, `CoreTypes.swift` mirrors the JSON types under the names the core gives them (with one exception: the core's `Environment` is `MachineEnvironment` in Swift, because SwiftUI already has an `Environment`), `Invitation+Link.swift` reads an invitation from its link, `CoreVersion.swift` gives the version of the rules, `IconFormat.swift` writes an icon as the report's format takes it or not at all (the app's one copy of the core's limit for an icon, which a test holds to the shared cases and to the core), and the two files named `+ExpressibleInJSON.swift` say which numbers can be sent at all (a size or a processor reading that is not finite is left out of the snapshot).

The intended direction of use between these folders:

| Folder | May use |
|---|---|
| `UI` | what `App`, `Observing` and `Wording` publish; nothing from `System`, `Storage` or the collectors directly |
| `App` | everything, to wire it together |
| `Wording` | `Core` types, `Support`, and the value types that `App` and `Observing` publish (`SessionState`, `SessionEngine.Failure`, `Screen`, `LiveCoverage`, `ReadinessFacts`, `NetworkObserverState`, `MoveToApplications.Progress` with the `Replacement`, `Version` and `Failure` it carries, `Removal.Progress`, `Removal.Copy`, `Removal.Leftover`, `ReportSending`, `SessionEndAsking.Occasion`), never their classes and nothing from `System`, `Storage` or the collectors |
| `Observing` | `System`, `Core`, `Support` |
| `Core` | `Sealing`, to have the report key of an invitation read |
| `Sealing` | `Core` types (the invitation), `Support` |
| `System` | `Core` (for the types it fills in), `Support`, and the mail `App` hands it to open as a draft |
| `Storage` | `Core` types (the invitation it holds), `Support` |

### How the Mac is read

Six readings in `System/` rest on decisions that are worth knowing before changing them.

**Which app the user is in.** Asking macOS for the frontmost application is not enough: menu bar apps, floating panels, launchers and overlays take clicks and typing without ever becoming frontmost. So `FocusResolver` watches three signals, and the most recent one wins: the frontmost app changed, a mouse click landed on a window (whoever owns it), or keyboard focus moved to another process (which needs the Accessibility permission). A signal is dropped once it stops being true; a click counts for as long as the clicked window stays on screen. Only the app is identified, by name: no window title is read. Clicks on the menu bar and the Dock are ignored, because clicking them is not using the process that draws them.

**One name per app.** Windows, connections, audio and processor time are read through different system interfaces, and they must land on the same row. `AppIdentity` is the one rule every reading uses: a process is named after the outermost `.app` in its path, so a helper process counts as its parent app, and a program outside any app bundle is named after its executable, with two refinements in `ProgramName` (a pure rule, with tests): an executable named only by its version, such as `~/.local/share/claude/versions/2.1.332`, is named after the nearest folder above it that is neither a version nor a generic folder such as `versions` or `bin` ("claude"), so that every version of a tool has the same name; and a reverse-DNS executable inside a bundle such as an XPC service takes the name its bundle gives, when that is not reverse-DNS too ("GPU Host Task" rather than `com.apple.gpusw.ParavirtualizedGraphicsGPUTask`). Both depend only on the path and the bundle it names, so a process gets the same name every second. There are two special cases. The WebKit helper processes are shared by Safari and every other WebKit app, so they are grouped under one name of their own ([Limitations](limitations.md#how-the-macos-app-reads-things)). And because a file name can spell the same letters in two Unicode forms, composed or not, every name is put into the composed form, so that a name is the same text everywhere it is compared.

**Who owns a connection.** The network extension is sandboxed and cannot read programs installed outside `/Applications` and the system folders, so the signing identifier and location it reports can be empty. It always reports the process id, and the app, which is not sandboxed, looks the location up from that. The extension reports only to the app that has registered with it. The app registers when a session or a rehearsal starts under an invitation at the `full` level, and not at all at the `standard` level or in a rehearsal with no invitation; it disconnects when the session ends; connections seen while no app is registered are dropped, not stored. Getting ready for an invitation at the `full` level registers too, while its screen is shown and the observer is on, to say on the observer's row that it has been seen at work: `NetworkObserverProbe` keeps one boolean, that a connection was reported, and no app and no destination. `NetworkObserverRegistration` is the one holder of the connection to the extension, used by the probe and by `NetworkCollector`, which is the only one of the two that keeps what is reported, for the second it is reported in. It accepts a connection only from the Sapiens app signed by the same team as the extension itself.

**Which windows hide from capture.** macOS says which windows exclude themselves from screen capture in each window's sharing state, but only to a process that has the Screen Recording permission: without it, every window of every other app is reported as sharing nothing, as if each one hid. So `WindowList` takes a window to hide only while `CGPreflightScreenCaptureAccess()` says the permission is given (`WindowSharingState` is that rule, with tests), and `MacEnvironment` sends the same reading to the core as `canReadWhetherWindowsHideFromCapture`, so the core ignores hidden windows in any second the permission is missing and reports it as not covered. The permission is used for nothing else: the app never captures the screen.

**Which programs are parts of macOS.** `OperatingSystemPart` (a pure rule, with tests) and `CodeSignature` answer `isPartOfTheOperatingSystem`. A program is a part of macOS when all of these hold:

- it lives in macOS's own folders: `/System/` (which holds the cryptexes too), `/usr/` other than `/usr/local/`, `/bin/`, `/sbin/` or `/Library/Apple/`;
- it is not an app bundle directly inside a folder named `Applications`, or inside the `Utilities` folder of one: so Safari (in its cryptex), Notes, Terminal, Mail and the apps in `/System/Library/CoreServices/Applications` are never parts of macOS;
- its code signature satisfies the requirement `anchor apple`, which only Apple's own code meets. `anchor apple generic` would also accept every developer Apple has given a certificate, so it is not used. The check (`SecStaticCodeCheckValidity`) validates the signature and the code, and skips sealing every resource of a bundle, which is what made it slow.

An app is a part of macOS only when every program the host has seen under its name is one, so a program elsewhere that names itself like a system service makes the app "not a part". The shared WebKit helpers are never a part, because their work is done for Safari and the other apps that show web pages. The signature is read only for programs in macOS's own folders, and kept for each program.

**Which camera and microphone devices are in use.** Nothing here opens a device or needs a permission: every reading below came back the same from a process whose permission for the camera and the microphone had never been asked. `CamerasAndSoundInputs` takes the readings only on the macOS they were seen working on, which is 26, and says on any earlier one that neither list can be read.

- *Sound inputs.* `AudioActivity` asks Core Audio for the processes with sound input running, as it did for microphone use, and for each one the devices in its input list (`kAudioProcessPropertyDevices`). `AudioDeviceReading` reads what each device declares: its transport type, its maker, whether it has input streams, and the driver that publishes it. `SoundInputsOfAnApp` (a pure rule, with tests) makes the entries: a device with no input stream is left out, because voice processing puts the speakers in the input list; an input list that could not be read is one input of no known kind; an empty list is no entry at all, and the rules, which know from `microphoneApps` that the app listened, count how long it did so with none. For each device it also reads whether the app, while it plays, has it in its output list (the device's own output streams stand in when that list cannot be read), and sends that as a fact: a device that takes sound in both ways passes the first filter, and the rules decide what the report says of it. macOS names the parts of a combined device there and never the combined device.
- *Cameras.* `CameraList` asks Core Media I/O for the cameras, and for each its transport type, the extension that provides it and whether it is running somewhere (`kCMIODevicePropertyDeviceIsRunningSomewhere`), which is the app's "in use". AVFoundation's `isInUseByAnotherApplication` was seen to stay false while a camera was in use, and is not used. `CamerasInUse` (a pure rule, with tests) sends every camera with its provider, and sends `isInUse` only for a camera a part of macOS provides: "in use" was seen to read truthfully for the built-in camera only, and for a camera a program provides it may also read while nothing reads the camera. For every other camera it sends `null`, and the rules decide what the report says of it.
- *The kind a device declares.* `DeviceTransport` (a pure rule, with tests) translates the transport type both lists use: built in, provided by a program (`virtual`), combined (`aggregate`), and external for USB, Thunderbolt, FireWire, Bluetooth, HDMI and DisplayPort. Every other code is `unknown`, the two of a phone used as a device included, until that reading has been seen.
- *Who provides it.* `DeviceProviderProgram` answers `isPartOfTheOperatingSystem` for a provider by finding its program and holding it to the same rule as an app (`OperatingSystemPart`, with the `anchor apple` requirement). A sound driver is looked for among macOS's own drivers in `/System/Library/Audio/Plug-Ins/HAL`. A camera's provider is an extension that is running, so it is looked for among the running programs whose name is in the provider's identifier, and taken only when its code signature carries that identifier. A provider that is not found is not a part of macOS. What a provider or a device says of itself (maker, transport type) decides nothing here. The answer for a sound driver is kept for each identifier. For a camera's provider only "a part of macOS" is kept for good: a provider that was not found is asked about again after a minute (`ProviderAnswers`, with tests), so an extension that was not yet running at the first reading is not left out until the app is opened again.

### Where the macOS app does not match this yet

`scripts/check.sh` holds the views and the wording to the table above in what it can see: what each imports, and that neither names a type declared in `System/`, `Storage/` or `Observing/Collectors/`. The rest of the Swift side is held to it by review only. The known gaps, so nobody is surprised by them:

- **Connections are received outside `System/`.** `Observing/Collectors/NetworkObserverRegistration.swift` speaks to the network extension over XPC itself, and `NetworkCollector.swift` beside it names each connection's app through `System/AppIdentity`.
- **`App/` acts on the Mac itself in three places.** `App/AppActions.swift` shows files in Finder, asks where to save and opens the site; `App/MacRemovalSteps.swift` moves the app to the Bin and quits; `App/Removal.swift` deletes the Application Support folder. The table lets `App` use everything, but these are actions on the Mac that `System/` would otherwise hold.
- **The macOS app assembles the snapshot itself**, in Swift, parallel to what the Rust poller does for a Rust host.
- **The wire format is fixed on the domain's own types.** The domain uses no JSON library, but the attributes that set the field names and refuse unknown fields sit on its types.

### Where the Windows host does not match this yet

The state of the Windows port is kept on one page, [Porting to Windows](porting-to-windows.md): what is written, that none of it has been run on Windows, what each adapter reads and what was decided. It is not repeated here. Three things said there are departures from this page:

- **Connections are not read**, so a session on Windows reports them as not covered ([Connections](porting-to-windows.md#connections)).
- **Camera and microphone devices are not read**, so a session on Windows reports both as not covered and its report states nothing about either.
- **It misses some name twins.** `hasNameTwin` means the same on every system, [a name carried by more than one installed copy](#what-a-host-must-respect-in-what-it-sends), and the Windows adapter says it for fewer cases ([What was decided](porting-to-windows.md#what-was-decided-and-may-be-wrong)).
- **It seals with libraries, where the Mac app and the site use the platform's own cryptography.** [Formats](formats.md#the-sealed-report) says which and why.
