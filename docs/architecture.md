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
| `sapiens-application` | The session that runs the rules, the session around it that restarts the rules when they fail, and the poller that fills a snapshot from the driven ports and counts the seconds it could not observe (`seconds_not_observed`). | domain, ports |
| `sapiens-ffi` | Driving adapter: a session as JSON over a C interface, for hosts not written in Rust. It holds every JSON step, in two public modules: `documents`, the two steps a Rust host takes from it (reading an invitation link and writing the report document), and `c_interface`, the session as JSON and the functions `sapiens-core` exports. | domain, ports |
| `adapter-replay` | Driven adapter: plays a recorded session back through the ports. Used by tests. It also holds the format of a [scenario](scenarios.md), the code that checks the evidence of the last second and the report of the session against what the scenario expects, which the two Rust ways of running a scenario share, and `invitation_links`, which writes an invitation as a link for the tests that read one: no host writes a link, the site does. | domain, ports |
| `adapter-windows` | Driven adapter: Windows. Reads windows, processes, audio, focus, input and the machine through the Win32 interface; [not yet run on Windows](porting-to-windows.md), and connections are not read. It also holds two calls to Windows that are no port and that the Windows host needs: `ConsoleClosing`, which holds the console's closing until the report is saved, and `IdleSleepHeldOff`, which keeps the machine from sleeping while nobody touches it during a session. They are here because `src/win32/` is the one place of the Windows code where `unsafe` is allowed, and the host forbids it ([Porting to Windows](porting-to-windows.md#the-user-interface)). | domain, ports |
| `sapiens-core` | Composition root for foreign hosts: the static library the macOS app links. It is also built as an ordinary Rust library, so that its tests call the same functions a foreign host does. | application, ffi |
| `sapiens-windows` (in `apps/windows`) | The Windows host: a composition root and the host application around it. `lib.rs` and `main.rs` are the root, which wires the Windows adapters to a poller and the host to the console, the clock and the desktop of this computer. The rest is the host itself, which is not layered into crates of its own while it is one console program: the way from a link to a saved report (`host.rs`), the loop that runs a session (`session.rs`), sealing with the five reviewed crates, the report's file, the mail draft and the wording ([Porting to Windows](porting-to-windows.md#the-user-interface)). | domain, application, ffi, adapter-windows |

This table is not a convention to remember. It is [a test](../core/crates/sapiens-core/tests/architecture.rs) that reads the dependencies from Cargo and fails when a crate reaches where it may not. [Conventions](conventions.md) says exactly what that test does and does not check.

## Inside the rules

`sapiens-domain` splits the judging by question, one module each:

| Module | Answers |
|---|---|
| `judge/sample` | What did each app do this second? |
| `judge/input` | Where did the user's input go? |
| `judge/focus` | Is anyone at the keyboard, and which app has focus? |
| `judge/history` | What has each app done all session? |
| `judge/followed_app` | What is held about one app the rules follow: its history, and what was learnt of where it comes from? |
| `judge/forgotten` | What is kept of an app the rules stopped following once it went quiet: its seconds of each use, for the report? |
| `judge/usage` | How is the app being used, and why is that the answer? It adds up the last minute and gives the use and its reason. |
| `judge/standing` | How does an app stand after this second? It takes the use and the reason from `judge/usage` and adds the privacy flags, the six surfaces and whether the app is user-facing. |
| `judge/reaction` | Does its activity follow the user's input? |
| `judge/family` | Which apps started which? |
| `judge/ai` | Does it look like AI tooling, and how sure are we? |
| `judge/coverage` | What could not be seen, right now and over the session? |
| `judge/devices` | Which camera and microphone devices were in use, does a program provide them, for how long, and what level do they reach together? |
| `judge/timeline` | Which app had focus, and when? |
| `judge/conclusion` | What evidence did the whole session produce? |
| `listed` | The lists of names, one file for each: `ai_tools` (which destinations are AI services, and which names are known tools?) and `face_and_voice_programs` (which names are programs made to change a face or a voice?). A list of names that bears on a finding lives here and nowhere else. |

Beside the judging sit the types of [the two formats](formats.md), one per file: `invitation` (with `policy`, `observation_level`, `invitation_version`, `utc_timestamp`, `logo`, `email_address` and `report_key`, each of which refuses a value the format does not allow, `small_image`, the check of a small image written as a `data:` URL that the logo and an app's `icon` are held to, and `base64`, which reads its standard base64), `invitation_link` and `base64url` for the link an invitation travels as, `snapshot`, `environment` and `device_facts` for what a host shows the rules each second, `origin` for what a host learnt of where an app comes from, `evidence` for what the judge says of each app each second and `evidence_line` for one line of it, `session_opening` and `session_closing` for what a host says at the start and the end, `conclude_refusal` for why a session could not be concluded, `report_writer` for the version and build a host states of itself at the end, `session_evidence` for what the judge saw over a session, and `session_report`, which is made from an opening, a closing and that evidence, with `report_version` and the parts of a report: `blind_spot`, `focus_stretch` and `camera_and_microphone`. `field_of_a_later_version` and `required_nullable` say how a field is read that a later version added or that must be written even when it is null. `civil_date` turns a count of days into the date `utc_timestamp` writes, and `duration_in_words` and `plural` hold how the lines of evidence say a duration and a count.

The judge knows nothing of invitations or policies: it reports evidence. The session in `sapiens-application` holds the opening it began with, and at the end has the report made under that opening's invitation.

The domain uses no JSON library, so it cannot turn a link into an invitation by itself: it supplies how each of the two link forms starts, the reading of the part that carries the invitation, and the base64url coding, and the JSON adapter (`sapiens-ffi`) joins them with the JSON step. Nothing in the core that ships writes a link.

## The driven ports

What the rules need from a machine. Each is a small trait in [`sapiens-ports/src/driven`](../core/crates/sapiens-ports/src/driven/mod.rs).

| Port | Supplies |
|---|---|
| `WindowSource` | In one reading: the windows on screen, front to back, without the system's own menu bar, dock or taskbar, each under the name of its app and with its width and height in points, and the app of each window that hides from capture while off screen |
| `ProcessSource` | Processor use per app as a percentage of one core, and where an app comes from, including whether it is a part of the operating system. Reading where an app comes from may be slow the first time, so an adapter keeps what it has read for each program. `reset` is called when a session starts, so that the first second counts only processor time used after it. It also forgets which programs were seen under each app's name and what started them, so that where an app comes from is told only from programs that ran during the session |
| `InputSource` | Running totals of keys, clicks and scrolls |
| `AudioSource` | Which apps are using the microphone and which are playing audio, and the sound input devices each listening app has, with the kind each declares and who provides it. An adapter must not open the devices |
| `CameraSource` | The cameras there are, with the kind each declares, who provides it and whether it is in use. An adapter must not open one |
| `FocusSource` | The app the user is really interacting with, by its name, and how many whole seconds ago the last input from the keyboard or the mouse was. The adapter names the app however long ago that was; the rules decide when nobody is there |
| `NetworkFeed` | New connections by app since the last time it was asked, with how many of them had a program it could not name, and whether connections can be observed at all. It is drained once when a session starts, so that connections opened before the session are not counted in it |
| `EnvironmentSource` | Displays, mirroring, virtual machine, whether keyboard focus can be read, whether input is being counted, whether it can be read which windows hide from capture, and whether microphone devices and cameras can be read |

One rule binds them together: **an app has one name, and every adapter uses it.** Windows, connections, audio and processor use only add up if they land on the same app. Naming is the adapter's work on every port: a port hands the rules names, never process ids, and the poller names nothing. An adapter leaves out no window, focus or sound because the process behind it could not be opened: it names it by the same rule from whatever the system still says of it.

An adapter reads the machine and translates what it finds into the facts a port asks for (this window hides from capture; this program is unsigned). It makes no judgement about what those facts mean. That belongs to the rules.

## Two ways in

A host reaches the rules in one of two ways.

**A host written in Rust** implements the driven ports and hands them to a `Poller`. `begin()` begins a session under its opening and takes the starting readings, each `tick()` reads every port, builds the snapshot and returns the evidence of that second, and `conclude()` returns the report of the session. A host passes `tick()` the time it has run on a clock that is never set back, and the poller works out from it the seconds no tick came in, by [the rule below](#what-a-host-must-respect-in-what-it-sends). There is no other way to start: a session that was not begun cannot be concluded. This is how the Windows host works. A Rust host uses the JSON adapter (`sapiens-ffi`) for the two steps that are JSON and nothing else, both in its module `documents`: `invitation_from_link` reads an invitation from a link, and `session_report_document` writes the concluded report as the document a host seals and saves, the same bytes the reply to `sapiens_session_conclude` holds. It writes no JSON of its own and does not drive a session through the adapter's JSON functions, which are in the module `c_interface`: the architecture test fails when a source file of the Windows host names anything of `sapiens_ffi` but `documents`.

**A host written in anything else** links `sapiens-core` and speaks JSON through the C functions in [`sapiens_core.h`](../core/crates/sapiens-core/include/sapiens_core.h). It builds the snapshot itself. This is how the macOS app works, from Swift.

```mermaid
sequenceDiagram
    participant Host
    participant Core as sapiens-core
    Host->>Core: begin {"invitation": … or null, "startedAt": …, "isRehearsal": …}
    Core-->>Host: {"opening": …, "secondsUntilItsMinutesRunOut": …, "level": …}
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
| `sapiens_session_begin` | `{"invitation": Invitation or null, "startedAt": time, "isRehearsal": bool}` | `{"opening": SessionOpening, "secondsUntilItsMinutesRunOut": number or null, "level": "standard" or "full"}`: the request as it was accepted, how many seconds after its start the session ends on schedule, which is the invitation's minutes, or `null` for a rehearsal, which no schedule ends, and the level the rules observe at, which is the invitation's, or the core's own for a rehearsal with none |
| `sapiens_session_observe` | `{"snapshot": SecondSnapshot, "environment": Environment}` | `{"evidenceThisSecond": EvidenceThisSecond}` |
| `sapiens_session_learn` | `{"origins": {"App name": Origin}}` | `{"evidenceThisSecond": EvidenceThisSecond}` |
| `sapiens_session_conclude` | `{"endedAt": time, "endedBy": "schedule" or "candidate", "writtenBy": {"version": text, "build": text}}` | [The report](formats.md#the-report) itself, with nothing around it: the reply is the document a host saves |
| `sapiens_invitation_from_link` | `{"link": "sapiens://invite/…" or "https://…/join/#…"}` | `{"invitation": Invitation, "secondsASessionLasts": number}`, where the number is how long a session under it lasts, by the same rule that ends one, or `{"refusal": {"reason": …, "problems": […]}}` when the link carries no invitation it can read, for [the reasons the site gives](formats.md#as-a-link) |
| `sapiens_not_covered_by_the_machine` | `{"environment": Environment}` | `{"notCovered": [BlindSpot]}`: what the machine itself will leave out of view in a session (more displays, mirroring, a virtual machine), in the words a session uses for them while they last. Keyboard focus, the counting of input, whether windows hide from capture, and the network are left out, because a host asks for them separately before a session or learns them only in one |
| `sapiens_report_writer` | `{"writtenBy": {"version": text, "build": text}}` | `{"writtenBy": …}` as accepted, or `{"error": …}` saying why the report format refuses it. A host asks before a session begins, so that a build whose identity the report cannot carry refuses to start instead of ending a whole session with no report |
| any of the seven that take a request, on failure | | `{"error": "what went wrong"}`, with `"rulesMustRestart": true` beside it only when the session refuses calls until its rules are restarted |
| `sapiens_session_restart_rules` | a session | None. The session keeps the opening it began with and starts its rules afresh; the report then says how far into the session they restarted, and covers only the seconds after. The core does this itself when the rules fail, so a host calls it only for a session that answered `{"error": …}` to say an earlier call failed |
| `sapiens_session_free` | a session | None. The session is released |
| `sapiens_string_free` | a reply | None. The reply is released |
| `sapiens_core_version` | none | The version of the rules, as a static string |

A request is passed as two arguments, `request_utf8_json` and `request_byte_count`: the JSON as UTF-8 and its length in bytes. A time is UTC in ISO 8601 with a `Z`, as in [the formats](formats.md). Reading an invitation from its link needs no session, and neither does asking what the machine will leave uncovered.

Properties of the protocol worth knowing:

- **Unknown fields are refused.** A misspelt field name is an error, not a silent "nothing seen".
- **What was in view is always stated.** `observe` refuses a request that leaves out `environment`, any of its eight fields, or the snapshot's `isNetworkVisible`. The other fields of a snapshot may be left out and then mean "nothing seen"; a coverage fact left out would mean "everything was in view", and the core does not assume that for a host.
- **The reply to `conclude` is the report, byte for byte.** A host keeps the reply as it arrived and does not write the report again: it saves those bytes for a rehearsal, which the core writes with no finding in them, and [seals](formats.md#the-sealed-report) exactly those bytes for a session, so what the interviewer opens is what the core wrote. A refusal is still `{"error": …}`: a report has no field named `error`, and a reader of reports refuses a document with one.
- **`learn` does not move time.** Only `observe` adds a second, so asking again never counts anything twice.
- **The core does not read a clock.** The host says when the session started and ended; the core counts the seconds it was shown. When a session's minutes run out is the core's rule all the same, because it is a function of the invitation alone: the reply to `begin` says after how many seconds, and a Rust host asks the opening (`SessionOpening::have_its_minutes_run_out`). A host ends the session on schedule once that many seconds have passed since it began, the second that completes them included. It measures them on a clock that only runs forward, never as the difference of two readings of the wall clock, which can be set while a session runs, and states `endedAt` as `startedAt` plus the time that passed. The core does not refuse a closing whose `endedAt` is before its opening's `startedAt`: refusing would end the session with no report, and a report with odd times is worth more than none.
- **The host says which Sapiens it is.** `writtenBy` in the conclude request is the host's own `version` and `build`, which the core holds to [the format](formats.md#which-sapiens-wrote-it) and writes into the report as stated. `build` tells two builds of one version of one host apart; neither field names the operating system. The core cannot check either, and the report presents them as a statement. The macOS app reads its own from its bundle in `System/ThisBuild.swift`, and the Windows host is given its build when it is compiled. Each holds it to the format before a session begins: the macOS app through `sapiens_report_writer`, the Windows host through `ReportWriter::stating`.
- **`begin` forgets the session before it, and `conclude` ends the session.** A session that is not a rehearsal needs an invitation. Concluding a session that was not begun is an error, and so is concluding while `originsWanted` is not empty: the host answers with `learn` and concludes again. After `conclude` the core keeps nothing of the session.
- **Observing without `begin` still gives the evidence of each second**, as it did before sessions had a beginning. Such a session cannot be concluded.
- **Nothing unwinds into the host, and a failure of the rules does not end the session.** What happens when the rules fail is decided once, in `sapiens-application`, for both ways in: the session a host is given restarts the rules itself. `sapiens-application` makes it in one place and keeps the type to itself: `Poller::new` puts it around the rules it is given, and `sapiens_session_new` takes its session from `session_for_a_host()`, which the architecture test holds it to. When they fail in `observe` or `learn`, the reply is the evidence of the restarted rules, whose `notCovered` says that they restarted and how far into the session; when they fail in `conclude`, they are restarted and the session is concluded once more, so it still leaves a report that says what was lost. The session goes on under its opening. So an `{"error": …}` reply to `observe` or `learn` never means that the rules failed: it means the request was refused, and a host does not restart the rules for it, because that would throw away what they saw. Whatever the above did not catch, a failure in `begin` or a second failure in a row, is caught on each way in. The C interface answers `{"error": …, "rulesMustRestart": true}`, and the session refuses further calls, with the same mark, until `sapiens_session_restart_rules` is called on it. No other error reply carries the mark, so a host restarts the rules on it and on nothing else. The poller restarts the rules again, and a `conclude` that fails a second time answers a refusal that says so; it also catches a reading of the ports that fails, and that second is not shown to the rules and is stated as time not observed in the second after it. All of this depends on the library being built with unwinding panics, which the workspace sets explicitly.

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
- **A window's `width` and `height` are in points, of the frame that is drawn**: pixels at 100% scaling, whatever the scaling of the display the window is on, without a shadow or a border the system does not draw. The rules hold their sizes in points ([the numbers, in one place](how-it-works.md#the-numbers-in-one-place)), so a host that is given physical pixels divides by the display's scale before it sends them.
- **A window's `alpha` runs from 0, fully transparent, to 1, solid.**
- **`input` counts presses, each one once**: a key when it goes down, a modifier key (Shift, Control, Option or Alt, Command or the Windows key, Caps Lock) not at all, a mouse button when it goes down, and each scroll event the system delivers.
- **`focusedApp` is the app with keyboard focus however long the user has been away, and `secondsSinceTheLastInput` is the whole seconds since the last input of any kind**, movement of the mouse included, which `input` does not count. The rules hold the threshold ([the numbers, in one place](how-it-works.md#the-numbers-in-one-place)): past it without input no app has focus, so the timeline and the usage stop there on every system. A host holds no such number. A host that leaves the field out says 0.
- **`appsOfOffScreenWindowsHiddenFromCapture` names the app of each window that hides from capture while off screen**, once per window, so an app with two such windows is named twice.
- **A connection burst's `destinations` holds only the destinations that had a name or an address.** `count` is every new connection, so it can be larger than the number of destinations.
- **`microphoneApps` are the apps using the microphone, and `playingApps` those with audio output running.** On or off only; nothing says that sound was kept.
- **`soundInputs` holds one entry for each sound input an app that uses the microphone has, and `cameras` one for each camera there is.** Each says the kind the device declares (`builtIn`, `external`, `phone`, `software` for one a program provides, `combined`, `unknown`), its `provider` (`identifier`, `maker`, and `isPartOfTheOperatingSystem`) or none when that could not be read. A sound input also says `isAlsoASoundOutputOfTheApp`: whether the app, while it plays, has the same device among its sound outputs, which is what an app that cancels echo leaves in its input list. The name of a device is not a field, and a host does not read it: it can hold a person's name, and the rules write none. A camera says `isInUse`, which has no default: `true`, `false`, or `null` when the host could not read it or has not seen that reading tell the truth for such a camera. The rules never state a camera with `null` as in use. A host translates what the system says into these and decides nothing: [the rules derive](how-it-works.md#camera-and-microphone-devices) whether a program provides a device. A combined device is sent as its parts; one that cannot be told into parts is sent as `combined`, which the rules take as not known. A `provider` says `isPartOfTheOperatingSystem` only when the host has shown it, and `false` when it cannot tell. A host never opens a camera or a microphone to read any of this.
- **`isNetworkVisible` is whether connections could be observed this second.** It has no default: a host that cannot observe connections says `false`, and the rules report it as not covered.
- **`connectionsOfProgramsThatCouldNotBeNamed` counts the new connections of this second whose program the host could not name**, for instance because it had quit. A host counts them here and files them under no app, never under a name of its own invention. The rules add them up and list them as not covered. A Rust host's `NetworkFeed` hands the count over with the connections by app. The field may be left out on the wire, where it then says 0, but a host that knows of such connections states them.
- **`secondsNotObservedBeforeThisOne` is how many whole seconds passed, on a clock that only runs forward, since the last `observe` without one**: the host's timer did not fire, a reading took longer than a second, or the machine slept. It is counted against the session's own schedule of one second each: the whole seconds since the first second observed, less the seconds already observed or already stated as not observed, so a tick that comes late and one that follows on time state nothing. On the Rust way in the poller counts it from the time the host passes to `tick()`. The rules list that time as not covered, in the second that follows it and in the report, with the total. `secondsCovered` still counts the seconds shown and nothing else, and the timeline and every "before the end" count it in its place, so what came after a gap is not moved earlier. The field may be left out on the wire, where it then says 0, but a host that knows of such time states it.

In an environment ([`Environment`](../core/crates/sapiens-domain/src/environment.rs)), which is a reading of the machine sent with every `observe`, not a fact about the session:

- **All eight fields are required**: `canReadKeyboardFocus`, `canCountInput`, `canReadWhetherWindowsHideFromCapture`, `canReadSoundInputs`, `canReadCameras`, `displayCount`, `isMirrored` and `isVirtualMachine`. A host that cannot read one says the value that reports a blind spot, as `adapter-windows` does for keyboard focus and for whether windows hide from capture on every system that is not Windows, where it reads nothing.
- **`canReadSoundInputs` and `canReadCameras` are whether the host could read, this second, each app's sound inputs and the cameras.** When one is `false`, the rules ignore that list for the second, the report lists it as not covered with how long, and that no camera was in use is not said. A host that has no reading yet says `false` for both, as `adapter-windows` does, and so does the macOS app wherever [its reading](#how-the-mac-is-read) was not seen to work.
- **Each says what could be read and never why not.** The rules word a blind spot by what was not read ("Keyboard focus cannot be read"), because the cause belongs to the system: a permission on macOS, a window that is not there on Windows. A host that wants to tell the candidate the cause says it in its own words, as the macOS app does on its getting-ready screen.
- **`canCountInput` is whether the host is counting keys, clicks and scrolls this second.** When it is `false`, the zeros in `input` mean nothing, and the rules list "Typing, clicks and scrolling" as not covered, with how long, so a counter that never started does not read as a candidate who touched nothing.
- **`canReadWhetherWindowsHideFromCapture` is whether the host could tell, this second, which windows hide from capture.** When it is `false`, the rules ignore every window's `isHiddenFromCapture` and every entry of `appsOfOffScreenWindowsHiddenFromCapture` that second, so a window said to hide is counted as an ordinary window and is never evidence, and the report lists "Windows hidden from screen sharing" as not covered, with how long. A host sends `false` whenever the system may answer for windows it cannot read: macOS says every window of another app hides from capture to a process without the Screen Recording permission.

In an origin ([`Origin`](../core/crates/sapiens-domain/src/origin.rs)):

- **`location` is shortened for display.** The rules show it and do not interpret it.
- **`launcher` is the nearest ancestor of the app's process that belongs to another app a person opens**, by that app's one name, and nothing when there is none or it is not known. An ancestor under the app's own name is passed over, so a helper is not started by its own app, and so is every ancestor that is the system's way of starting things and not an app someone chose: `launchd` and the shells of a terminal on macOS, Explorer, the command lines and the service hosts on Windows. So an app opened from the Dock, the Finder, the Start menu or the taskbar has no launcher, and a tool an app started through a shell has that app as its launcher, on every system. How a host tells an app a person opens from the rest is its translation: on macOS it is an ancestor inside an app bundle, and Windows, which has no bundle, [passes over what is inside the Windows folder and every console program](porting-to-windows.md#what-was-decided-and-may-be-wrong). A host looks at most 6 ancestors up. That number is a limit on cost and not a rule: the rules hold no depth, and both hosts use the same one so that the same behaviour gives the same family. A parent that cannot be the real one, because the system gave its process id to a program created after the child, is not a launcher.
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
- **An app can leave the list.** One that has been quiet for as long as history is kept second by second and never did anything that bears on an AI finding is forgotten, and counted afresh if it returns. Its seconds are kept for the report of the session. [How it works](how-it-works.md#what-the-rules-remember) has the rule.

### What the tests hold the two ways to

Every [recorded scenario](scenarios.md) is begun, run and concluded through the driven ports and through the C interface, and the two must give identical evidence for the last second and an identical report of the session, down to the bytes the C interface answers `conclude` with. The macOS app's tests run the same scenarios through its Swift bridge (`CoreSession`).

What they do not cover: the code in the macOS app that reads the Mac and fills the snapshot. That part has no automated test, beyond the pure rules it is split into.

## The macOS app

```
apps/macos/Sapiens/
  App/        the entry point and its delegate, the objects the app runs on, the engine that begins and concludes a session, the reasons to ask before a session starts, the question asked before a session ends, the states a session moves through and the screen each one shows, opening the window, the app's actions on Finder, the site, saving and the mail draft, the link that carries a sealed report to the site's report page and the mail that carries the link or the file, the link that opens the unsealed report on that page (in a Debug build only), and removing Sapiens from the Mac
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

The window shows one screen at a time. `App/Screen.swift` decides which, from the engine's state and failure, as a pure function with tests; `UI/Screens/SessionWindow.swift` shows that screen and, over it, the two sheets that are not screens: the question before replacing another copy in Applications and the removal of Sapiens. The screen of a report is handed `App/ReportTheCandidateSees.swift`: the invitation, the session's summary and what was not covered, and nothing else, so no view holds the finding of an app or the level of the camera and microphone part. The whole report stays with the engine, which seals and saves it and, in a debug build only, hands its bytes to "Read it as the interviewer". Each screen lays out the plain values it is given and calls the engine's actions; its words come from `Wording/`, or are written in the screen when only that screen says them. `App/AppDelegate.swift` receives invitation links, keeps the app open when the window closes, and asks `App/WindowRequests.swift` to bring the window forward. What quitting needs first is decided by `App/WhatQuittingNeedsFirst.swift`, a pure function with tests, from the session's state and from why Sapiens is asked to quit this time (`System/ReasonSapiensIsAskedToQuit.swift` reads that from the quit request itself, so a log out or shutdown that was called off leaves nothing remembered). `App/Quitting.swift` acts on that answer for the app delegate and asks it again once a session has ended for the quit, so what follows the end is decided by the same rule; both questions hold macOS's pending reply in one `App/PendingQuitReply.swift`. While a session runs it asks before quitting ends it, through `App/SessionEndAsking.swift`, which the window and the menu bar ask too; when the Mac logs out or shuts down it ends the session without asking, at the moment Sapiens is asked to quit and not when the shutdown is announced. A rehearsal is ended and saved without a question, because a rehearsal is never sent. The one thing that holds a quit up, a log out and a shutdown included, is a session's report that could not be saved: Sapiens then holds the only copy, so `App/ReportNotSavedAsking.swift` asks whether to save it elsewhere, quit without it or stay. It also gives the Dock its menu.

Getting ready is read by `Observing/Readiness.swift`, once a second and whenever the app comes forward, the displays change or the filter's configuration changes, for as long as its screen is shown: Accessibility, Screen & System Audio Recording, the conditions of the machine the core would note (asked of the core, so they are in its words), where the app is, and the network observer. For the sound inputs and the cameras it asks only whether each list can be read (`CamerasAndSoundInputs.whatCanBeReadWithoutReadingAnyDevice`), and reads no device: reading every one is the work of a session's second. `System/NetworkExtensionSetup.swift` asks macOS for the extension's properties and the filter's configuration, activates the extension and turns the filter on, and writes down what the system answered as `System/NetworkExtensionFacts.swift`; `Observing/NetworkObserverState.swift` turns those facts into the one state the checklist shows, as a pure function with tests. Asking for the extension's properties, rather than remembering what the app asked for, is what keeps the state right after a relaunch while macOS still waits for the candidate's approval.

`Observing/EvidenceMonitor.swift` is the macOS counterpart of the Rust poller: once a second it gathers a snapshot and calls the core, which keeps the evidence for the report. A second exists for the rules only when the monitor's timer fires, so two things guard it. `Observing/ObservationMacOSMustNotNapThrough.swift`, which `App/AppObjects.swift` puts around the Mac's observation, holds an activity (`System/WorkMacOSMustNotNapThrough.swift`) from the start of observing to its end, which tells macOS not to nap the app or let the Mac fall asleep from idleness. And the monitor reads a clock that is never set back and runs while the Mac sleeps (`Support/ClockThatIsNeverSetBack.swift`) the moment its timer fires, before it reads any device: the whole seconds by which the observations have fallen behind one a second (`Observing/SecondsNotObserved.swift`, the same rule as the poller's) go to the core as `secondsNotObservedBeforeThisOne`, and the report states them as not covered instead of hiding them. A timer that fires late and then on time states nothing. Of each second it publishes only what is not covered right now, and what was not covered in the first second, as `Observing/LiveCoverage.swift`: the candidate is shown the session's state and its coverage, never which apps were seen or what was found, because showing a candidate live what counts would teach them how to avoid it. The interviewer reads the findings, in the report on the site. `App/AppObjects.swift` creates the one `CoreSession` and gives it to the Mac's observation (`Observing/MacObservation.swift`), which makes the monitor, and to `App/SessionEngine.swift`. The engine begins the session through the core when the candidate starts it, with the invitation and the start time, observes it at the level the core answers `begin` with, and concludes it when the candidate ends it or the invitation's minutes run out. Before every `begin`, `Core/CoreSession.swift` asks the core whether the report can carry this build's `version` and `build` (`sapiens_report_writer`), so a build it cannot starts no session and says why, and restarts the rules, so a session left refusing calls by an earlier failure never keeps the next one from beginning. When a reply carries `rulesMustRestart` it restarts the rules: in a second, which then counts as not observed, and in `conclude`, which it then asks once more. The length of a session is measured on the clock that is never set back, against the seconds the core answered `begin` with, which the session's state holds as the moment it ends for the session screen, the menu bar and the Dock; the end the engine reports is the start plus the time that passed, so a change of the Mac's clock during a session neither lengthens or shortens it nor puts its end before its start. It then hands what is saved to `Storage/ReportFiles.swift`, which writes it to a file unchanged: for a rehearsal the bytes the core answered with, and for a session those bytes sealed. A sealed report never replaces an earlier one: a second report of the same title and day is saved with ` 2` after the date, as the Windows host does. A later rehearsal of the same title and day replaces the earlier one. The file, the sealed bytes and what came of sending them are `App/FinishedReport.swift`, which saves, saves again and saves elsewhere; the engine keeps one only while the session's state is finished, and drops it when it leaves that state.

`Sealing/SealedReport.swift` seals the report of a session to the invitation's `reportKey`, as [Formats](formats.md#the-sealed-report) says, with CryptoKit and Foundation's compression and nothing else. The app holds no reading key and has no code that opens a sealed report; its tests open what it seals with an opener of their own, against [the shared cases](formats.md#the-shared-cases). The engine seals a report once and saves it: saving again or elsewhere writes the same sealed bytes, and no file of a session holds the report unsealed. `Sealing/ReportKey.swift` has CryptoKit read the key when an invitation link arrives, and `Core/Invitation+Link.swift` refuses the invitation as `invalid` when it is no point on the curve, so a session never ends with a report that cannot be sealed.

"Send the report" asks the engine for the saved file, which the engine writes again from the sealed bytes it still holds when the file is no longer where it was, and makes `App/ReportMail.swift`: addressed to the invitation's `interviewerEmail`, with the file attached and the address of the site's report page, in the words of `Wording/ReportMailWording.swift`. It never carries the report as a link ([Formats](formats.md#as-a-file-in-a-mail-draft)). `System/MailDraft.swift` opens it as a draft through the system's mail composing service (`NSSharingService`, `composeEmail`), and the candidate sends it. What came of that is an `App/ReportSending.swift`, which the engine keeps with the finished session and the screen is given as a value: the report screen says that the draft opened and is sent when the candidate presses Send, or that no draft could be opened, and in every case gives the address and the saved file to send by hand. A rehearsal has no such action.

`Core/` is split by what a caller needs: `CoreCall.swift` makes one call to the core and reads its reply or its refusal, `CoreSession.swift` wraps a session and, of the reply to `conclude`, keeps the bytes and reads only `ReportAsTheAppReadsIt.swift` (the invitation, the session's summary and what was not covered), so a report with a value this build's full mirror does not know is still sealed and saved; while a session runs the monitor likewise reads only what is not covered and which origins are wanted, `CoreTypes.swift` mirrors the JSON types under the names the core gives them (with one exception: the core's `Environment` is `MachineEnvironment` in Swift, because SwiftUI already has an `Environment`), `CoreTypes+FullReport.swift` mirrors the evidence of a second and the full report, which only the tests and the previews read and which a Release build does not contain, as it does not contain the calls of `CoreSession` that return them, `Invitation+Link.swift` reads an invitation from its link, `CoreVersion.swift` gives the version of the rules, `IconFormat.swift` writes an icon as the report's format takes it or not at all (the app's one copy of the core's limit for an icon, which a test holds to the shared cases and to the core), and the two files named `+ExpressibleInJSON.swift` say which numbers can be sent at all (a size or a processor reading that is not finite is left out of the snapshot).

The intended direction of use between these folders:

| Folder | May use |
|---|---|
| `UI` | what `App`, `Observing` and `Wording` publish; nothing from `System`, `Storage` or the collectors directly |
| `App` | everything, to wire it together |
| `Wording` | `Core` types, `Support`, and the value types that `App` and `Observing` publish (`SessionState`, `SessionEngine.Failure`, `Screen`, `LiveCoverage`, `ReadinessFacts`, `NetworkObserverState`, `MoveToApplications.Progress` with the `Replacement`, `Version` and `Failure` it carries, `Removal.Progress`, `Removal.Copy`, `Removal.Leftover`, `ReportSending`, `SessionEndAsking.Occasion`, `ReasonToAskBeforeStarting`), never their classes and nothing from `System`, `Storage` or the collectors |
| `Observing` | `System`, `Core`, `Support` |
| `Core` | `Sealing`, to have the report key of an invitation read |
| `Sealing` | `Core` types (the invitation), `Support` |
| `System` | `Core` (for the types it fills in), `Support`, and the mail `App` hands it to open as a draft |
| `Storage` | `Core` types (the invitation it holds), `Support` |

### How the Mac is read

Six readings in `System/` rest on decisions that are worth knowing before changing them.

**Which app the user is in.** Asking macOS for the frontmost application is not enough: menu bar apps, floating panels, launchers and overlays take clicks and typing without ever becoming frontmost. So `FocusResolver` watches three signals, and the most recent one wins: the frontmost app changed, a mouse click landed on a window (whoever owns it), or keyboard focus moved to another process (which needs the Accessibility permission). A signal is dropped once it stops being true; a click counts for as long as the clicked window stays on screen. Only the app is identified, by name: no window title is read. Clicks on the menu bar and the Dock are ignored, because clicking them is not using the process that draws them.

**One name per app.** Windows, connections, audio and processor time are read through different system interfaces, and they must land on the same row. `AppIdentity` is the one rule every reading uses: a process is named after the outermost `.app` in its path, so a helper process counts as its parent app, and a program outside any app bundle is named after its executable, with two refinements in `ProgramName` (a pure rule, with tests): an executable named only by its version, such as `~/.local/share/claude/versions/2.1.332`, is named after the nearest folder above it that is neither a version nor a generic folder such as `versions` or `bin` ("claude"), so that every version of a tool has the same name; and a reverse-DNS executable inside a bundle such as an XPC service takes the name its bundle gives, when that is not reverse-DNS too ("GPU Host Task" rather than `com.apple.gpusw.ParavirtualizedGraphicsGPUTask`). Both depend only on the path and the bundle it names, so a process gets the same name every second. When the path of a process cannot be read, it is named by the same rule from the name the process table still gives it, and a process with neither is left out; its window, its focus and its sound are all named through `ProcessSampler`, so they land on one row. There are two special cases. The WebKit helper processes are shared by Safari and every other WebKit app, so they are grouped under one name of their own ([Limitations](limitations.md#how-the-macos-app-reads-things)). And because a file name can spell the same letters in two Unicode forms, composed or not, every name is put into the composed form, so that a name is the same text everywhere it is compared.

**Who owns a connection.** The network extension is sandboxed and cannot read programs installed outside `/Applications` and the system folders, so the location it reports can be empty. It always reports the process id, and the app, which is not sandboxed, looks the location up from that. When neither gives a location, because the program has already quit, the connection is not filed under an invented app such as "unknown": `NetworkCollector` counts it for no app, the snapshot carries the count as `connectionsOfProgramsThatCouldNotBeNamed`, and the report states it as not covered. The extension reports only to the app that has registered with it. The app registers when a session or a rehearsal starts under an invitation at the `full` level, and not at all at the `standard` level or in a rehearsal with no invitation; it disconnects when the session ends; connections seen while no app is registered are dropped, not stored. Getting ready for an invitation at the `full` level registers too, while its screen is shown and the observer is on, to say on the observer's row that it has been seen at work: `NetworkObserverProbe` keeps one boolean, that a connection was reported, and no app and no destination. `NetworkObserverRegistration` is the one holder of the connection to the extension, used by the probe and by `NetworkCollector`, which is the only one of the two that keeps what is reported, for the second it is reported in. It accepts a connection only from the Sapiens app signed by the same team as the extension itself.

**Which windows hide from capture.** macOS says which windows exclude themselves from screen capture in each window's sharing state, but only to a process that has the Screen Recording permission: without it, every window of every other app is reported as sharing nothing, as if each one hid. So `WindowList` takes a window to hide only while `CGPreflightScreenCaptureAccess()` says the permission is given (`WindowSharingState` is that rule, with tests), and `EnvironmentOfThisMac` sends the same reading to the core as `canReadWhetherWindowsHideFromCapture`, so the core ignores hidden windows in any second the permission is missing and reports it as not covered. The permission is used for nothing else: the app never captures the screen.

**Which programs are parts of macOS.** `OperatingSystemPart` (a pure rule, with tests) and `CodeSignature` answer `isPartOfTheOperatingSystem`. A program is a part of macOS when all of these hold:

- it lives in macOS's own folders: `/System/` (which holds the cryptexes too), `/usr/` other than `/usr/local/`, `/bin/`, `/sbin/` or `/Library/Apple/`;
- it is not an app bundle directly inside a folder named `Applications`, or inside the `Utilities` folder of one: so Safari (in its cryptex), Notes, Terminal, Mail and the apps in `/System/Library/CoreServices/Applications` are never parts of macOS;
- its code signature satisfies the requirement `anchor apple`, which only Apple's own code meets. `anchor apple generic` would also accept every developer Apple has given a certificate, so it is not used. The check (`SecStaticCodeCheckValidity`) validates the signature and the code, and skips sealing every resource of a bundle, which is what made it slow.

An app is a part of macOS only when every program the host has seen under its name is one, so a program elsewhere that names itself like a system service makes the app "not a part". The shared WebKit helpers are never a part, because their work is done for Safari and the other apps that show web pages. The signature is read only for programs in macOS's own folders, and kept for each program.

**Where an app comes from.** `ProcessSampler` names each process and measures processor time, and hands every program it names to `OriginsOfApps`, which remembers the programs and the launcher of each app and keeps what was read of each program. The origin itself is made by `OriginOfAnApp`, a pure rule with tests: a twin is more than one app bundle under the name, the origin describes the program whose location sorts first, and the shared WebKit helpers are never a part of macOS and carry no icon. `LauncherSearch`, also pure and tested, walks up from a process to the nearest ancestor inside an app bundle of another name. It reads no more ancestors than [every host reads](#what-a-host-must-respect-in-what-it-sends).

**How a program is signed.** `CodeSignature` answers `signature` with the meanings the Windows adapter gives the same words:

- `unsigned` when the program carries no signature;
- `selfSigned` when it is signed with no identity at all (ad hoc, as a program built on this Mac is), or when its signature is valid but does not lead back to Apple: the requirement `anchor apple generic` fails, or the certificate is one the Mac does not trust;
- `developer` only when the check (`SecStaticCodeCheckValidity`, against `anchor apple generic`, without sealing every resource of a bundle) succeeds, so the signature is valid, the code is the code that was signed, and the certificate is one Apple gave;
- `unknown` when the program cannot be read or the check fails for any other reason, for instance because the app was updated while it ran and the code on disk is no longer the code that was signed. A reading that failed is never held against an app.

The answer is kept for each program, because the check is slower than reading the signature's facts.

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

The state of the Windows port is kept on one page, [Porting to Windows](porting-to-windows.md): what is written, that none of it has been run on Windows, what each adapter reads and what was decided. It is not repeated here. Four things said there are departures from this page:

- **Connections are not read**, so a session on Windows reports them as not covered ([Connections](porting-to-windows.md#connections)).
- **Camera and microphone devices are not read**, so a session on Windows reports both as not covered and its report states nothing about either.
- **It misses some name twins.** `hasNameTwin` means the same on every system, [a name carried by more than one installed copy](#what-a-host-must-respect-in-what-it-sends), and the Windows adapter says it for fewer cases ([What was decided](porting-to-windows.md#what-was-decided-and-may-be-wrong)).
- **It seals with libraries, where the Mac app and the site use the platform's own cryptography.** [Formats](formats.md#the-sealed-report) says which and why.
