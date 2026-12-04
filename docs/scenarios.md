# Scenarios

A scenario is a recorded session with the evidence it must end on. Scenarios are how Sapiens' behaviour is specified: they read as a description, they run as a test, and they run on every host.

They live in [`core/fixtures/scenarios/`](../core/fixtures/scenarios/), one JSON file each.

## What one looks like

This is `video-call-with-hidden-toolbar`, shortened a little.

```json
{
  "name": "video-call-with-hidden-toolbar",
  "description": "A video call app keeps its floating toolbar out of screen capture, uses the microphone and plays audio for ten minutes while the candidate types in an editor. This is what an honest remote interview looks like: privacy flags, and no AI finding.",
  "steps": [
    {
      "repeat": 600,
      "snapshot": {
        "windows": [
          { "app": "Meeting", "width": 480, "height": 320, "isNormalLevel": false, "isHiddenFromCapture": true },
          { "app": "Meeting", "width": 1200, "height": 800 },
          { "app": "Editor", "width": 1200, "height": 800 }
        ],
        "focusedApp": "Editor",
        "input": { "keys": 4 },
        "microphoneApps": ["Meeting"],
        "playingApps": ["Meeting"]
      }
    }
  ],
  "expect": {
    "apps": [
      { "app": "Meeting", "finding": "none", "flagsContain": ["Used the microphone", "hidden from screen capture"] },
      { "app": "Editor", "finding": "none" }
    ]
  }
}
```

## The format

| Field | Meaning |
|---|---|
| `name` | Must equal the file name. |
| `description` | What the situation is and why the expected evidence is right. Write it for a person. |
| `steps` | The session, in order. Each step is one `snapshot`, played `repeat` times (default 1), with an optional `environment`. |
| `loops` | Plays the whole list of steps this many times, for sessions with a rhythm (default 1). |
| `origins` | Where named apps come from. An app not listed is an ordinary one: signed by a developer, installed normally, started by nothing in particular, and not a part of the operating system. |
| `session.begin` | How the session begins, exactly as a host says it: `invitation` (an [invitation](formats.md#the-invitation) or `null`), `startedAt` and `isRehearsal`. Left out, the scenario runs as a rehearsal with no invitation, whose report carries no finding: a scenario that expects a finding in the report states a session under an invitation. |
| `session.conclude` | How the session is concluded: `endedAt` and `endedBy`. Left out, it ends on schedule. |
| `expect.apps` | What the evidence of the last second must say about each named app. |
| `expect.notCovered` | What the last second must list as not covered: the `what` of each blind spot, in order. |
| `expect.sessionReport` | What [the report](formats.md#the-report) of the concluded session must say. |

A `snapshot` is one second: the fields of [`SecondSnapshot`](../core/crates/sapiens-domain/src/snapshot.rs), in camelCase. Everything in it defaults to "nothing seen", so a snapshot lists only what happened.

An `environment` is the reading of the machine that goes with the snapshot: the fields of [`Environment`](../core/crates/sapiens-domain/src/environment.rs).

The coverage facts are the one place where a scenario is shorter than what a host sends. A host must state `isNetworkVisible` and all eight fields of the environment with every second, and the core refuses a request without them. A scenario states only the ones that differ from a machine with everything in view: connections observable, keyboard focus readable, which windows hide from capture readable, microphone devices and cameras readable, one display, no mirroring, no virtual machine. The players fill in the rest before the core sees the step: `adapter-replay` for the two Rust ways, and the Swift scenario test for the third. What a scenario leaves out, these facts, the session's beginning and end and the origin of an app it does not describe, is written once, in [`what-a-scenario-leaves-out.json`](../core/fixtures/formats/what-a-scenario-leaves-out.json): the Swift test reads it, and a test of `adapter-replay` holds its own defaults to it.

An expectation checks only what it names:

| Field | Checks |
|---|---|
| `finding` | `"none"`, `"aiUse"`, `"suspected"` or `"hiddenAssistant"` |
| `usage` | `"activeUse"`, `"passiveUse"`, `"background"` or `"idle"`: how the app is being used in the last second |
| `evidenceContains` | Each entry matches a line of the AI evidence: `seen` appears in the line's `seen`, `measure`, when stated, equals the line's `measure`, and `services`, when stated, equals the line's `services` |
| `flagsContain` | Each text appears somewhere in the privacy flags |
| `isAbsent` | The app is not in the evidence of the last second at all |

What can be expected of the report, under `expect.sessionReport`:

| Field | Checks |
|---|---|
| `hasInvitation` | Whether the report carries an invitation |
| `isRehearsal` | Whether the report is marked as a rehearsal |
| `endedBy` | `"schedule"` or `"candidate"` |
| `secondsCovered` | How many seconds were observed |
| `notCovered` | The `what` of everything not covered at any time in the session, in order |
| `timeline` | The stretches of focus, exactly: `app`, `fromSecond`, `toSecond` |
| `partsOfTheOperatingSystemLeftOut` | How many parts of the operating system the report left out |
| `apps[].isAbsent` | The named app is not in the report's apps |
| `apps[].hasFinding` | Whether the named app has a finding in the report. In a rehearsal it never has |
| `apps[].isWithinPolicy` | Whether the named app's finding is within the invitation's policy. Fails when the app has no finding |
| `apps[].microphoneSeconds` | Seconds the named app used the microphone |
| `apps[].hasIcon` | Whether the named app carries an icon in the report |
| `cameraAndMicrophone` | The report's camera and microphone part, exactly: `cameras` is every camera line in order, and `soundInputs` and `programsByName` every app with its `lines` in order, so an empty list says that nothing is stated. A line is expected by its `seen`, which appears in the line's `seen`, and when stated by its `measure`, which equals the line's, and its `note`, which appears in the line's. `finding` is required: `null` when the part has no level, or its `level` and `softwareDevices`, which equal the report's |

Whatever a scenario expects, every scenario is begun and concluded. In a scenario that is a session, the finding and evidence of each app in the report must be those of the last second; in one that is a rehearsal, no app in the report may have a finding or an icon.

A misspelt field anywhere is an error. A typo cannot quietly weaken a scenario.

## Where they run

Every scenario runs three ways:

1. Through the driven ports, with `adapter-replay` standing in for the operating system.
2. Through the C interface, as a foreign host would call it.
3. Through the macOS app's Swift bridge.

Ways 1 and 2 must produce identical evidence for the last second and an identical report of the session, byte for byte, and both are checked against the scenario's expectations by the same code, which `adapter-replay` holds with the format of a scenario (`Scenario::check_evidence_this_second` and `Scenario::check_session_report`). Way 3 checks the same expectations with a checker of its own, written in Swift, so a new kind of expectation has to be added in both places.

```sh
cargo test -p sapiens-core --test scenarios   # ways 1 and 2
sh scripts/check.sh                           # all three
```

## The scenarios there are

**Honest setups that must come out clean**

| Scenario | Guards against |
|---|---|
| `normal-work` | Flagging ordinary work in an editor and a browser |
| `video-call-with-hidden-toolbar` | Flagging a call app that hides its toolbar and uses the microphone |
| `call-app-and-editor-assistant` | Treating two unrelated apps as parts of one tool |
| `password-manager-next-to-a-chat-tab` | Flagging an app that hides, because another app uses AI |
| `ai-vendor-documentation` | Counting a vendor's website as use of its service |
| `one-second-hidden-window` | Letting one odd second decide a verdict |
| `unknown-keyboard-focus` | Calling an app "reactive" when nobody knows where the input went |
| `capture-exclusion-unreadable` | Taking windows that macOS says hide from capture as evidence when whether they hide could not be read |

**AI in plain view**

| Scenario | Shows |
|---|---|
| `ai-in-the-open` | A chat site in a browser is plain AI use |
| `command-line-agent` | A windowless agent started from a terminal is plain AI use |
| `editor-completion-helper` | An editor's helper is plain AI use, and may react to typing |
| `dictation-tool` | A visible tool that listens and uses a model is plain AI use |
| `local-model-runtime` | A program that runs models locally is recognised by its exact name |

**Things worth a look, and the serious finding**

| Scenario | Shows |
|---|---|
| `hidden-overlay-assistant` | AI, a hidden overlay, a microphone and a speech service |
| `split-across-programs` | A hider and the program it started are judged together |
| `finding-outlives-activity` | A finding survives the app going quiet, and says how long ago it was |
| `hidden-windows-kept-off-screen` | Hidden windows that were never on screen are one level down |
| `unsigned-program-hides-and-listens` | Hiding and listening with no listed service, from an unsigned program |
| `reacts-to-typing-while-hidden` | Hiding and reacting, from a self-signed program |

**The report itself**

| Scenario | Shows |
|---|---|
| `blind-spots-are-reported` | What could not be seen is said |
| `time-not-observed-and-connections-of-programs-not-named` | Time nothing was observed and connections no program was named for are said, on both ways in, and the timeline keeps that time in its place |
| `policy-ai-not-allowed` | AI in plain view is outside a policy that does not allow AI |
| `policy-ai-allowed-if-disclosed` | The same session is within a policy that allows disclosed AI |
| `policy-ai-allowed` | The same session is within a policy that allows AI |
| `policy-ai-allowed-hidden-assistant` | A tool kept out of sight is never within policy |
| `rehearsal-with-no-invitation` | A rehearsal alone is reported as one, with no invitation, and its report leaves out the finding the rules made |
| `session-ended-by-the-candidate` | The report says who ended the session |
| `timeline-merges-consecutive-seconds` | The timeline has one stretch per run of seconds in the same app |
| `focus-ends-after-two-minutes-without-input` | An app keeps focus up to 119 seconds without input and no app has it from 120, by the rules and not by the host |
| `icons-only-beside-findings` | The report carries an app's icon only beside a finding, and only one the host read |
| `parts-of-the-operating-system-left-out` | Services of the operating system that only ran in the background are counted, not listed; one that contacted a listed service keeps its finding, and an unsigned helper named like a system service stays listed |

**Camera and microphone**

These state facts and the level of the camera and microphone part, and must raise no app's finding and no flag: a test plays each of them again without its devices and holds the findings, the flags and the apps of the report to be the same.

| Scenario | Shows |
|---|---|
| `call-on-the-built-in-camera-and-microphone` | A call on the built-in camera and microphone is stated plainly, with no caution and nothing left uncovered |
| `call-with-a-software-microphone` | A sound input a program provides is stated with the maker of what provides it and with what else reads the same, and gives the part the level Software device in use |
| `call-app-that-plays-into-a-software-device` | A device a call app plays into, which an app that cancels echo lists among its inputs, is not stated as a sound input of the app, and raises no level |
| `sound-inputs-of-an-app-unreadable` | An app that listens with no sound input listed has the line of a microphone that could not be identified, and is listed as not covered without being named there |
| `voice-changer-holding-the-microphone` | A program that uses the microphone under a listed name is stated as a match by name, apart from the sound inputs, on a host that cannot read sound inputs or cameras, and alone gives no level |
| `software-camera-behind-the-call` | A camera a program provides, in use with the built-in camera, is stated as fitting both readings, because which app read which is not known, and is worth a closer look. No host produces this yet |
| `call-on-a-software-camera-and-a-software-microphone` | A software camera and a software microphone in one session give the part the level Worth a closer look, and each line still says what else reads the same |
| `software-camera-and-microphone-beside-a-voice-changer` | The same devices beside a program matched by name as made to change a face or a voice give the part its highest level, Likely altered camera or voice |
| `software-camera-whose-use-cannot-be-read` | A camera a program provides whose use the host could not read, as on a Mac today, is stated as nothing: the built-in camera keeps its line, and whether the other was in use is listed as not covered, and it raises no level |
| `call-with-the-camera-off` | A camera listed in every second and in use in none makes the report say that no camera was in use |
| `no-camera-listed` | A session in which no camera was ever listed does not say that no camera was in use, and lists the cameras as not covered |
| `camera-and-microphone-devices-unreadable` | A host that cannot read these devices has both listed as not covered, and nothing is stated, not even that no camera was in use |
| `rehearsal-with-a-software-camera` | The report of a rehearsal holds no camera line, no microphone line and no level |

## Adding one

1. Write the situation as a file in `core/fixtures/scenarios/`, with a description that says why the expected evidence is right.
2. Run `cargo test -p sapiens-core --test scenarios`. It will fail if the rules disagree.
3. Change the rules, or change your mind, until it passes for the right reason.
4. Add its line to the tables above.

When you add a scenario for something that should be flagged, add the nearest honest one beside it.
