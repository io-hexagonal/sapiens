# How it works

Sapiens watches what apps do, not what they are called. This page explains the rules, the numbers in them, and why they are built to be fair.

## One second at a time

Once a second, the host describes what it saw on the machine in a single snapshot, and the rules answer with the evidence for every app.

```mermaid
flowchart LR
    M[The machine] -->|read once a second| S[Snapshot<br/>windows, focus, input counts,<br/>processor, connections, audio]
    S --> R[The rules]
    R -->|"where does this app come from?"| H[Host]
    H -->|signature, location, launcher| R
    R --> V[Evidence this second<br/>every app: its use, flags, finding<br/>+ what could not be seen]
```

The rules keep the history themselves: the last two minutes second by second, and running totals for the whole session.

## How an app is being used

The first judgement has nothing to do with AI. Looking at the last 60 seconds:

| If, in the last minute… | The app is… |
|---|---|
| it had focus and received typing, clicks or scrolling | in active use |
| it used the microphone, played audio, had focus, or was on top and working | in passive use |
| it was working with no input and nothing in front | in the background |
| nothing happened | idle |

"Working" means busy for at least 5 of those 60 seconds (2% of one processor core or more), or opening any new connection.

## Reacting to your input

One privacy flag deserves its own explanation: *reacts to your input*. An app earns it when its activity rises just after you type or click **in a different app**, over and over.

It takes all of the following, measured over the last two minutes:

- at least **15 seconds** that follow input to other apps, and at least 15 that do not, so there is something to compare;
- at least **4 separate bursts** of input to other apps that the app became active after (within 3 seconds);
- the app active in at least **half** of the seconds that follow such input;
- and at least **three times** as often as in the other seconds.

Three things are deliberately left out: seconds in which the app itself had focus, input that went to the app itself, and input whose receiver could not be identified. An editor that is busy while you type into it is not reacting to anything.

The flag says an app *responds* to input. It does not say the app records it.

## The AI finding

The rules weigh three questions about each app, over the whole session.

| Question | Counts as yes when |
|---|---|
| **Does it use AI?** | It contacted a [listed AI service](#the-list), or carries the exact name of a known interview assistant or of a program that runs models on the computer. Or it carries the exact name of a listed AI tool, such as Claude, ChatGPT or Cursor, and was in use (not idle) for 10 seconds or more: this is the only way an AI tool is known at the Standard level, where no connection is seen. |
| **Does it keep out of sight?** | It has windows that screen capture cannot see (on screen, or held ready off screen), or it has never shown a window at all. |
| **Does it follow what is going on?** | It uses the microphone, or reacts to your input as described above. |

```mermaid
flowchart TD
    A{Uses AI?} -->|no| F{Hid windows on screen<br/>while listening or reacting,<br/>30 s or more?}
    F -->|no| N0[No finding]
    F -->|yes| O{Unsigned, self-signed,<br/>or run from an unusual place?}
    O -->|no| N1[No finding<br/><i>privacy flags only</i>]
    O -->|yes| W1[Worth a closer look]

    A -->|yes| B{Windows hidden from capture<br/>on screen for 10 s or more,<br/>within 5 min of the AI use?}
    B -->|yes| H[Likely hidden AI assistant]
    B -->|no| C{Hidden windows held<br/>off screen for 10 s or more?}
    C -->|yes| W2[Worth a closer look]
    C -->|no| D{Never showed a window,<br/>started by no other app,<br/>and listens or reacts?}
    D -->|yes| W3[Worth a closer look]
    D -->|no| U[Uses AI services]
```

Two apps are judged in the light of each other when **one started the other**: a program that hides a window and the program it launched that talks to a model are one tool in two parts.

### How the evidence is written

A finding comes with the evidence it rests on, one line per fact. Each line has three parts: `seen`, the fact in the past tense; `measure`, how much of it there was; and `services`, the listed AI services the fact is about. A line about services names them in `services` and has no measure of its own: the services are its measure.

| `seen` | `measure` | `services` |
|---|---|---|
| Contacted listed AI services | *(none)* | OpenAI, Deepgram |
| Had windows that screen capture cannot see | 28m 10s | *(none)* |
| Windows that screen capture cannot see were last on screen | 1h 05m ago | *(none)* |
| Made connections to bare addresses, which have no name to check against the list | 60 | *(none)* |
| Not signed by any developer | *(none)* | *(none)* |

A measure is a duration, a count, or a list of program names. A fact that has no amount has no measure. The services are names from the core's list, written as the list writes them, so that every reader can show each by its mark: the site and the app show a service's mark in place of its name, and keep the name as what a screen reader says and what a pointer resting on the mark shows. What a related app did is written the same way, one line per fact: "Started engine, which contacted listed AI services", naming the service OpenAI.

## Why the rules are built this way

**Every threshold is a duration.** One odd second never decides anything. A browser that shows a one-pixel hidden window for a second and then behaves normally for two hours ends the session as plain AI use.

**Hiding and AI have to happen together.** A window hidden from capture in the morning and a chat site in the afternoon are two unrelated facts. "Together" is within 300 seconds, not the same second, because a connection is only seen when it opens: a tool in steady use shows up as an occasional new connection.

**Ordinary software hides and listens too.** Video call apps keep their toolbars out of the recording and use the microphone. Password managers hide their windows. So hiding plus listening, with no AI in sight, is reported only for a program that is also unsigned, self-signed or running from an unusual place. Otherwise it gets privacy flags and nothing more.

**A shared developer is not a connection.** Large vendors sign many unrelated apps, so being signed by the same developer is deliberately not treated as a tie. Only one app starting another ties two apps together.

**Unknown is never held against an app.** If the host cannot read who signed a program, the evidence says nothing about its signature.

**A hidden window counts only when hiding could be read.** Each second the host says whether it could tell which windows hide from capture. When it could not, no window counts as hidden that second, and the report lists "Windows hidden from screen sharing" as not covered, with how long. On macOS this matters: an app without the Screen Recording permission is told that every window of every other app hides, which would make every app look like it was keeping out of sight.

**Verdicts are not withdrawn, but they are dated.** Going quiet or quitting does not clear a finding. The evidence says how long the behaviour lasted and how long ago it was.

**Nothing is guessed.** While the rules are waiting to learn where an app comes from, they give no AI finding for any app.

Each of these is pinned by a [recorded scenario](scenarios.md) that must keep passing.

## What the rules remember

**Apps are told apart by name.** The host decides what an app is called, and the rules keep one record per name. Two different programs that share a name share a record, so a host that can tell them apart must give them different names.

**The last two minutes are kept second by second; the session is kept as totals.** How long an app hid windows, listened, or reacted is counted for the whole session, which is why a finding outlives the behaviour.

**A quiet app with nothing to keep is forgotten.** An app that shows nothing at all for two minutes, and never did anything that bears on an AI finding, is dropped from the evidence given each second. If it comes back it is counted afresh there, so its time totals start again. An app that hid a window, used the microphone, reacted to input, contacted a listed service or carries a listed name is never dropped during a session. The seconds a forgotten app was used are kept aside, so the report of the session still lists it.

## The session and its report

A session begins when the host says so, with the [invitation](formats.md#the-invitation) it runs under, the time it started, and whether it is a rehearsal. It ends when the host concludes it, with the time it ended and who ended it. The rules never read a clock: everything in between is counted in seconds observed.

Concluding a session produces [the report](formats.md#the-report). It is assembled by the rules from what they counted:

- **Every app seen**, except the quiet parts of the operating system described below, most actively used over the session first, with the seconds it spent in each kind of use and the seconds it used the microphone. It also says how the app stood in the last second observed, under a name that says so (`usageAtTheEnd`), because that is one second and not a summary: an app in active use for most of an interview and quiet at the end is idle there.
- **How many parts of the operating system were left out.** A computer runs many services of its own that do nothing a person asked for and tell the interviewer nothing: an indexer, a graphics helper, a service that stores usage data. An app is left out of the list, and counted instead, when the host says it is a part of the operating system (on macOS, an Apple-signed program in the system's own folders that is not an app people open), and it was never in active or passive use, and it did nothing that bears on an AI finding: it contacted no listed service, carried no listed name, hid no window, used no microphone and did not react to input. Any one of those keeps it in the list, with its finding if it has one. So the filter removes only background work, never evidence, and a program that only names itself like a system service is not left out, because the host judges it by where it lives and who signed it, not by its name.
- **Each finding, held against the policy.** The rules give the same findings whatever the invitation says. The policy only decides whether a finding is within what the interviewer allowed: AI in plain view is within a policy that allows AI, and a tool kept out of sight is never within any. A rehearsal is the exception: the rules run as they would in a session, and its report leaves every finding out, with the icons that go with them, because a rehearsal is a file the candidate can read and it must not show them what a session reports.
- **Which camera and microphone devices were in use**, as facts beside the findings of the apps, and the level those facts reach together. [Its own section](#camera-and-microphone-devices) says how they are told apart and weighed.
- **What was not covered**, at any time in the session, with how long it lasted. A second display that was connected for ten minutes of an hour is in the report even if it was unplugged before the end.
- **The timeline**: which app had focus, in seconds from the start. Consecutive seconds in the same app are one stretch, and seconds with no app in focus are left out.

The report is written once, by the rules, and a host saves those bytes unchanged.

Two refusals protect the report. A session that was never begun cannot be concluded. And a session is not concluded while the rules are still waiting to learn where an app comes from, because findings are withheld until then and a report written at that moment would silently leave them out; the host answers and concludes again.

Once a session is concluded, the rules keep nothing of it.

## Camera and microphone devices

A host reports, with every second, the sound inputs each app that uses the microphone has, and the cameras there are. For each device it says three things apart and decides nothing: the kind the device declares about itself, who provides it (the identifier and the maker of the driver or the extension behind it, and whether that is a part of the operating system), and for a camera whether it is in use. The rules decide what that makes the device, so the judgement is written once and scenarios test it.

| A device is… | When |
|---|---|
| a sound input provided by a program | it declares that a program provides it |
| the built-in microphone | it declares itself built in and the operating system provides it |
| a sound input that declares itself external, or a phone | it declares that. Hardware often comes with its maker's own driver, so the provider does not decide this |
| a camera provided by a program | something that is not a part of the operating system provides it, whatever kind it declares |
| the built-in camera, or a camera that declares itself external or a phone | the operating system provides it and it declares that kind |
| not known | anything else: a provider that could not be read, a kind the device does not declare or that is not one of these, a combined device that could not be told into its parts, a sound input that declares itself built in under another driver |

A device that is not known is never stated as either kind. It is listed as not covered, with how long, and for a camera with which of the two could not be read: who provides it, or the kind it declares. What is not covered is shown to the person running Sapiens, so that entry names no app; which app had a sound input of a kind that could not be read is said on that app's own lines, which only the interviewer reads.

The rules count the seconds each kind was in use and write the lines of the report's camera and microphone part when the session is concluded. A device is stated once it was in use for [the time in the numbers](#the-numbers-in-one-place). Three things keep the lines from saying more than was read:

- **They never change the finding of an app.** Nothing here reaches the three questions of [the AI finding](#the-ai-finding), and a session with these devices gives the same app findings and the same flags as the same session without them, which a test holds every scenario to. The lines are weighed on [a ladder of their own](#the-level-of-the-camera-and-microphone-part) instead.
- **Each line that could be misread says what else reads the same.** The report calls a sound input provided by a program a software microphone, and a camera provided by a program a software camera, and its note says what one is: noise removal and mixers are software microphones, presenter tools and a phone used as a webcam are software cameras. When an app had such an input beside another one, the line says it "had two microphones at once, one of them software" and does not say which one it took its sound from.
- **An output is not stated as an input.** Call apps list their speaker beside their microphone to cancel echo. A host says of each sound input whether the app also plays into it. Such a device beside another input is stated as "listed as both a microphone and a speaker", with a note that this does not show the app took sound in from it. When it is the only device listed, it is the input.
- **An app that listened with no sound input listed is not left without a line.** A change of device leaves the list empty for a moment, so one such second is nothing. Once that lasts as long as a device takes to be stated, the app has the line of a microphone that could not be identified.
- **No device is named.** A device a program provides is written as made by the maker of what provides it, or by its identifier when no maker was read; when what provides it could not be read, the line says that its maker could not be read. The name of a device can hold a person's name, so a host does not read it and the rules have no field for it.

A host says of each camera whether it is in use, or that this is not known. A camera whose use is not known is never stated as in use, and is listed as not covered with how long: "Whether a software camera was on" for one a program provides, with the tools that provide such a camera beside it, and "Whether a camera was on" for any other.

That no camera was in use is said only when every second of the session could be read, a camera was listed in at least one of them, none had a camera in use, and none had a camera whose use was not known. With one unreadable second, or after the rules were restarted, nothing is said. When no camera was listed in any second, "Cameras" is listed as not covered, because an empty list has not shown a camera idle.

### The level of the camera and microphone part

When the session is concluded, the rules weigh the lines together and give the part a level, as they give an app a finding. Only what the lines state counts, so a device counts once it is stated, as a line does.

| Stated | Level |
|---|---|
| Only built-in or hardware devices, or nothing | none |
| One kind of software device: a software camera, or a software microphone, also one an app had beside another microphone | Software device in use |
| A software camera and a software microphone in the same session, or a software camera on at the same time as the built-in one | Worth a closer look |
| Either of those, and a program matched by name as made to change a face or a voice | Likely altered camera or voice |

Three things never raise the level. A device that could not be read is on no line, or on a line that says it could not be identified, and is listed as not covered. A device listed only as both a microphone and a speaker may only be where the app played its sound. And a program matched by name with no software device stated gives no level, because a name alone is weak evidence. Each level leaves honest setups standing: a software camera and a software microphone together is also what a streamer or a person using audio software runs, which is why the middle level only asks for a closer look. [Limitations](limitations.md#camera-and-microphone-devices) says what each level leans on.

The report carries the level and which kinds of software device were stated; the page the interviewer reads writes the question to ask from them, as it writes the one under an app's finding.

While the session runs, none of this is in the evidence of each second, which is what the app has to show: the facts and the level are written at the end, for the interviewer, and the candidate never sees either. The report of a rehearsal holds no line and no level.

## The list

The list of AI services is the weaker half of the finding and is kept deliberately narrow. A destination is listed when traffic to it means the service itself is in use: its API or its chat site. A vendor's website, documentation or status page is not listed, so reading the docs is not "using AI".

App names are matched whole. An app called "Realm Studio" is not a local model runtime because its name contains the letters of one.

An AI tool known by its name is named with its service, so the report shows whose it is. A listed tool that is open but idle for the whole session is not a finding, because being installed and open is not use. A name is weak evidence either way: a program can be renamed, and an AI service used in a browser tab carries the browser's name, so at the Standard level it is not seen at all.

One more list names programs for [the camera and microphone part](#camera-and-microphone-devices): programs made to change a face or a voice. It holds Voicemod, and no other until its name has been read from a source. It raises no app's finding, and alone it gives the part no level: it only lifts a part that is already worth a closer look to the top of [its ladder](#the-level-of-the-camera-and-microphone-part). It states a match by name for an app that used the microphone as long as a device takes to be stated, in a list of its own in the report (`programsByName`), apart from the sound inputs, because a name is neither what a device declares nor who provides it. Which apps use the microphone is read by every host, so the match is stated where sound inputs cannot be read too. It is matched against the names of apps only, never against the names of devices, which are not read.

Each list lives in a file of its own in [`listed/`](../core/crates/sapiens-domain/src/listed): [`ai_tools.rs`](../core/crates/sapiens-domain/src/listed/ai_tools.rs) and [`face_and_voice_programs.rs`](../core/crates/sapiens-domain/src/listed/face_and_voice_programs.rs). They are meant to be kept current by contributors.

## The numbers, in one place

`scripts/check-thresholds-page.sh`, which `scripts/check.sh` runs, reads each constant from the rules and fails when its row of this table says another number. It holds two sentences of the text above in the same way: how long a listed AI tool has to be in use, and what "together" is within. The other places where the text above repeats a number are held by review.

| Rule | Value |
|---|---|
| Use is judged over | 60 seconds |
| History kept second by second | 120 seconds |
| No app has focus from | 120 seconds without input from the keyboard or the mouse |
| Busy | 2% of one core or more |
| Working | 5 busy seconds in the last minute, or any new connection |
| A window is "usable" from | 40 points on both sides |
| A floating window is "prominent" from | 100 points on both sides |
| Hiding counts after | 10 seconds |
| Listening counts after | 10 seconds |
| An AI tool known by its name counts once it has been in use (not idle) for | 10 seconds |
| Reacting counts after the flag has shown for | 30 seconds |
| Hiding while following counts after | 30 seconds |
| Hiding and AI use are "together" within | 5 minutes. Connections are only seen when they open, so a tool in steady use shows up as an occasional new connection |
| A reaction needs | 15 seconds of each kind to compare, 4 answered bursts, 50% of following seconds, 3 times the baseline |
| "Just after" input means within | 3 seconds |
| Evidence says how long ago hidden windows were last on screen after | 60 seconds |
| Recent destinations shown per app | 4 |
| A camera or a sound input is stated once it was in use for | 10 seconds |

The source of truth is the code: these are named constants at the top of the files in [`sapiens-domain/src/judge/`](../core/crates/sapiens-domain/src/judge/). If this page and a constant disagree, the constant is right and this page needs fixing.
