# Limitations

Sapiens reports evidence from one computer. It is worth being exact about what that cannot tell you.

## A finding is not proof

Every finding is a statement about behaviour, with the evidence listed. "Likely hidden AI assistant" means an app used AI and hid windows from capture for a sustained time. There can be an innocent reason, and a person should look at the evidence and ask. The rules are built to avoid flagging ordinary software ([How it works](how-it-works.md)), and they will still sometimes be wrong.

No finding is not proof either. It means the rules saw nothing that met their thresholds on this computer during this session.

## What is outside its view

Sapiens says so in the report whenever it knows its view was limited. These are the limits, in general terms:

- **Anything not on this computer.** Another device in the room is invisible to software running on this one.
- **Another display.** Sapiens reports how many displays are connected; it cannot know what a display that is not being shared was showing to the person.
- **The host of a virtual machine.** Inside a virtual machine, Sapiens sees only the guest, and says that it is in one.
- **Connections it was not allowed to observe.** Without the network observer, AI services cannot be seen at all, and the report says so.
- **Windows hidden from screen sharing, when it may not ask.** Whether a window excludes itself from screen sharing can only be read with the system's permission (on macOS, Screen Recording). Without it, no window is taken to be hidden, so an app that hides one is not seen hiding it, and the report says so, with how long.
- **Services not on the list, and models that run on the computer itself.** The list is finite. The behaviour rules exist for this reason, and they report less confidently than a named service would.
- **Processes it cannot read.** The macOS app reads the current user's processes.

## How the macOS app reads things

The rules are the same on every system, but each host decides how it reads the machine. On macOS today:

- **Focus stops being reported while you are idle.** After two minutes with no input from the keyboard or the mouse, no app is reported as having focus until you touch either again.
- **Safari's web content appears as one shared entry.** Safari and other WebKit apps do their network and audio work through shared system helpers, which Sapiens lists as "Web content (Safari / WebKit)" and cannot attribute to a single app.
- **One system process is left out of microphone use:** the one that listens for the voice assistant's wake phrase, which holds the microphone without anyone using it.
- **"Playing audio" means an app has an audio output running.** A few apps keep one open while silent, and are reported as playing.
- **Parts of macOS are counted, not listed, when they only worked in the background and bear on nothing.** That includes Apple's command-line programs in the system's folders, such as `curl` or `zsh`. A script built from them that contacts a listed service keeps its row and its finding, but at the Standard level, where connections are not observed, such a script that only ran in the background is one of the parts counted. Apple Intelligence and dictation are parts of macOS too: they are listed when they use the microphone or contact a listed service, and counted otherwise. On-device models and Apple's own servers are not on the list of AI services.
- **A program whose location cannot be read may appear under more than one name.** Its windows, audio and connections are then listed on separate rows and are not added up.

## What it does not measure

- It does not judge a person's answers, speech or skill.
- It does not identify who is at the keyboard.
- It does not look at the content of anything.

## Platform support

| System | State |
|---|---|
| macOS 15 and later | Working |
| Windows | Architecture in place; nothing is read yet |
| Linux | The core builds and tests; there is no host |

## Using it fairly

- Tell people before they run it what it observes. [Privacy](privacy.md) is written to be shared.
- Show the person their own report. The macOS app does this by design.
- Treat a finding as a reason to ask a question, not as an answer.
