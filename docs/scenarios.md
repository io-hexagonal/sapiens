# Scenarios

A scenario is a recorded session with the verdict it must end on. Scenarios are how Sapiens' behaviour is specified: they read as a description, they run as a test, and they run on every host.

They live in [`core/fixtures/scenarios/`](../core/fixtures/scenarios/), one JSON file each.

## What one looks like

This is `video-call-with-hidden-toolbar`, shortened a little.

```json
{
  "name": "video-call-with-hidden-toolbar",
  "description": "A video call app keeps its floating toolbar out of screen capture, uses the microphone and plays audio for ten minutes while the candidate types in an editor. This is what an honest remote interview looks like: privacy flags, and no AI verdict.",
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
        "recordingApps": ["Meeting"],
        "playingApps": ["Meeting"]
      }
    }
  ],
  "expect": {
    "apps": [
      { "app": "Meeting", "ai": "none", "flagsContain": ["Used the microphone", "hidden from screen capture"] },
      { "app": "Editor", "ai": "none" }
    ]
  }
}
```

## The format

| Field | Meaning |
|---|---|
| `name` | Must equal the file name. |
| `description` | What the situation is and why the verdict is right. Write it for a person. |
| `steps` | The session, in order. Each step is one snapshot, played `repeat` times (default 1), with an optional `context`. |
| `loops` | Plays the whole list of steps this many times, for sessions with a rhythm (default 1). |
| `origins` | Where named apps come from. An app not listed is an ordinary one: signed by a developer, installed normally, started by nothing in particular. |
| `expect.apps` | What the last report must say about each named app. |
| `expect.notes` | How many blind-spot notes the last report must carry. |

A `snapshot` is one second: the fields of [`SecondSnapshot`](../core/crates/sapiens-domain/src/snapshot.rs), in camelCase. Everything defaults to "nothing seen", so a snapshot lists only what happened.

An expectation checks only what it names:

| Field | Checks |
|---|---|
| `ai` | `"none"`, `"aiUse"`, `"suspected"` or `"hiddenAssistant"` |
| `assessment` | `"activeUse"`, `"passiveUse"`, `"background"` or `"idle"` |
| `evidenceContains` | Each text appears somewhere in the AI evidence |
| `flagsContain` | Each text appears somewhere in the privacy flags |
| `absent` | The app is not in the report at all |

A misspelt field anywhere is an error. A typo cannot quietly weaken a scenario.

## Where they run

Every scenario runs three ways:

1. Through the driven ports, with `adapter-replay` standing in for the operating system.
2. Through the C interface, as a foreign host would call it.
3. Through the macOS app's Swift bridge.

Ways 1 and 2 must produce identical reports, and both are checked against the scenario's expectations by the same code. Way 3 checks the same expectations with a checker of its own, written in Swift, so a new kind of expectation has to be added in both places.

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
| `verdict-outlives-activity` | A finding survives the app going quiet, and says how long ago it was |
| `hidden-windows-kept-off-screen` | Hidden windows that were never on screen are one level down |
| `unsigned-program-hides-and-listens` | Hiding and listening with no listed service, from an unsigned program |
| `reacts-to-typing-while-hidden` | Hiding and reacting, from a self-signed program |

**The report itself**

| Scenario | Shows |
|---|---|
| `blind-spots-are-reported` | What could not be seen is said |

## Adding one

1. Write the situation as a file in `core/fixtures/scenarios/`, with a description that says why the verdict is right.
2. Run `cargo test -p sapiens-core --test scenarios`. It will fail if the rules disagree.
3. Change the rules, or change your mind, until it passes for the right reason.
4. Add its line to the tables above.

When you add a scenario for something that should be flagged, add the nearest honest one beside it.
