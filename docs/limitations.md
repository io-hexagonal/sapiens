# Limitations

Sapiens reports evidence from one computer. It is worth being exact about what that cannot tell you.

## A finding is not proof

Every finding is a statement about behaviour, with the evidence listed. "Likely hidden AI assistant" means an app used AI and hid windows from capture for a sustained time. There can be an innocent reason, and a person should look at the evidence and ask. The rules are built to avoid flagging ordinary software ([How it works](how-it-works.md)), and they will still sometimes be wrong.

No finding is not proof either. It means the rules saw nothing that met their thresholds on this computer during this session.

## What the seal shows and what it does not

The report of a session reaches the interviewer sealed ([Formats](formats.md#the-sealed-report)). It is worth being exact about what that gives, because it gives less than the word suggests.

What it shows:

- **Nobody read this file on the way.** Only the reading key in the interviewer's browser opens it. The candidate cannot read the file they send, and nobody who gets hold of the file or the mail can.
- **Nobody changed this file after it was sealed.** A change to any byte makes it unopenable, and the report page says so.
- **The report belongs to this invitation, as the interviewer made it.** It is sealed under the invitation's id, and one moved under another invitation does not open. The interviewer's browser also keeps a digest of the whole invitation, and refuses a report whose session ran under an invitation with another policy, level, start, length or any other field. Without that, a candidate could change `notAllowed` to `allowed` in the link, run the unmodified app, and send a report that opened as unchanged.
- **Not, by its length, whether there is a finding.** A sealed report is padded to a whole number of buckets of 16,384 bytes, and always travels as an attached file, so one with a finding and its icon is as long as one without and travels the same way. The padding has a limit: a report that outgrows one bucket is 16,384 bytes longer, and a report grows with the length of the session, the number of apps and the icons of apps with findings. Two or three findings with large icons can reach a second bucket, and so can a very long session with none.

What it does not show:

- **Which app wrote the report.** The key a report is sealed to is public: it travels in the invitation link, so anyone who has the link can seal anything to it. The seal stops a file from being edited, and it does not stop someone from writing a different report and sealing that. Sapiens is open source, so a person can also build an app that observes less or reports differently.
- **That the version it states is true.** The report says which Sapiens wrote it, a version and a build, and the report page shows that as a statement. A rebuilt app can say any version it likes.
- **That the candidate could not learn what the session found.** The seal keeps the candidate from reading one file. It does not keep them from learning its content another way, with the unmodified app and no rebuilding: they can put a key of their own in the place of `reportKey` in the invitation link, run a session, and open the report with their own reading key. That report does not open for the interviewer, whose kept key holds another report key and another digest, so it cannot be passed off; but the candidate has read what a session on their Mac reports, and can then run the real one. A rehearsal does not give them this: its report carries no finding. What a candidate reads this way is what the rules found once, not how to avoid them, and nothing short of the operating system vouching for the app prevents it.
- **That this is the only session, or the one the interviewer sat in.** Nothing limits an invitation to one session or to its scheduled time. A candidate can open the same link again and run another session the day before or the hour after, and each report opens as unchanged for the same invitation. Only the times tell them apart: the report page shows the time the invitation scheduled beside the time the session ran, and says plainly when no part of the session ran within the scheduled time or when it was observed for less than half the minutes asked for. A candidate who runs two sessions within the scheduled time and sends the one they prefer is not caught by this.

Confirming that a report comes from an unmodified Sapiens needs the operating system to vouch for the app that sealed it. On macOS that is Apple's App Attest, in which Apple signs a statement that a key belongs to a genuine copy of an app. Sapiens does not do this yet; it is a later step, and until then "opened unchanged" means unchanged since it was sealed, under the invitation as it was made, and nothing more. App Attest would answer the first two limits above. It would not answer the last one, since the genuine app wrote each of those reports.

More limits follow from having no server:

- **The reading key lives in one browser.** If the interviewer clears the site's data and has not saved the reading key, the report cannot be opened by anyone.
- **A reading key is only as good as where it came from.** The report page cannot tell whose key it is given. An interviewer who took a reading key from somebody else, in a file or a message, would be shown that person's reports as opened unchanged. The key to give the page is the one the interviewer saved when they made the invitation, and no other.
- **Other sites on the same host could read the keys.** A browser gives local storage to a whole origin. Published as a GitHub Pages project site, the pages share theirs with every other Pages site of the same owner. A release needs the site on a domain of its own ([The site](site.md#publishing)).
- **Sending is the candidate's act.** Sapiens opens a mail draft and the candidate presses Send. A report that never arrives was not sent; Sapiens cannot send it for them, and it cannot tell the interviewer that a session was run and its report kept back.

## What is outside its view

Sapiens says so in the report whenever it knows its view was limited. These are the limits, in general terms:

- **Anything not on this computer.** Another device in the room is invisible to software running on this one.
- **Another display.** Sapiens reports how many displays are connected; it cannot know what a display that is not being shared was showing to the person.
- **The host of a virtual machine.** Inside a virtual machine, Sapiens sees only the guest, and says that it is in one.
- **Connections it was not allowed to observe.** Without the network observer, AI services cannot be seen at all, and the report says so.
- **Camera and microphone devices, when the host cannot read them.** The report then states nothing about them, not even that no camera was in use, and lists them as not covered. [Camera and microphone devices](#camera-and-microphone-devices) says what is not shown even when they are read.
- **Windows hidden from screen sharing, when it may not ask.** Whether a window excludes itself from screen sharing can only be read with the system's permission (on macOS, Screen Recording). Without it, no window is taken to be hidden, so an app that hides one is not seen hiding it, and the report says so, with how long.
- **Services not on the list, and models that run on the computer itself.** The list is finite. The behaviour rules exist for this reason, and they report less confidently than a named service would.
- **Processes it cannot read.** The macOS app reads the current user's processes.

## Camera and microphone devices

The report states which camera and microphone devices were in use on the computer, whether a program provides them, and for how long, and gives those facts a level together ([Formats](formats.md#the-level-of-the-camera-and-microphone-part)). It reads the plumbing and never the content, and that decides what it can and cannot show.

- **It is not a detector of a changed face or voice.** Sapiens reads no picture and no sound, so it cannot tell whether either was changed, and no line says so. Its level weighs only which devices were in use.
- **A device provided by a program is not a changed face or voice.** Noise removal, a mixer, audio-interface software, a recording tool, a presenter or background tool, a camera maker's own software and a phone used as a webcam all provide such a device. That is why these lines never change the finding of an app, why each says beside it what else reads the same, and why one kind of software device alone only says "Software device in use".
- **"Worth a closer look" also fits streamers and audio software.** A software camera and a software microphone in the same session is what a streamer, a podcaster, a person with noise removal and a presenter tool, or anyone running audio software beside a camera tool has. A software camera on at the same time as the built-in one is what a presenter or background tool reading the real camera looks like. This level says that the setup is worth asking about, and nothing about the person.
- **"Likely altered camera or voice" leans on a name match.** What lifts a part from "Worth a closer look" to this level is an app whose name is on the short list of programs made to change a face or a voice, and that used the microphone. A name is weak evidence: a program on the list can run for another purpose, a renamed one is missed, and the list holds only the names read from a source. Without such a name, the same devices stay at "Worth a closer look".
- **A device that could not be read, or that may only be an output, never raises the level.** So a host that cannot read these devices, as on Windows and on macOS 15, gives no level from devices, and a software camera whose use the Mac cannot read yet does not count. A level that is missing is not a sign that nothing was in use.
- **The candidate does not see the level.** The interviewer reads it on the report page, with its question. The app shows it to nobody, and the report of a rehearsal, which the candidate can read, holds none.
- **A device that reads as hardware does not show that the picture or the voice is the person's own.** A second computer can make the picture and pass it in through a capture adapter, which this computer sees as an ordinary camera. A hardware voice changer and a face changed on the phone used as the camera read the same way. Nothing on this computer shows any of them, and no later version of these readings will: what is made off the machine is out of its view.
- **Whether a camera or microphone that reports itself as hardware really is is not known.** An external device and a phone are stated by what they declare about themselves, and the report says so on the line. The built-in camera and microphone are the exception: they are stated only when the operating system itself provides them.
- **Which app read a camera is not known.** A camera in use was in use by something on the computer. When the built-in camera and a camera provided by a program were both in use, that fits a program reading the real camera and passing it on, and it equally fits an app reading the built-in camera directly.
- **"No camera was in use" covers only the seconds Sapiens could read, and is said only of a camera that was seen.** It is said when every second of the session could be read, a camera was listed in at least one of them, none had a camera in use, and none had a camera whose use could not be read. A call with the camera switched off looks the same. When no camera was ever listed, the report lists "Cameras" as not covered and says that whether one was in use is not known: an empty list has not shown a camera idle.
- **A device in use for only a few seconds is not stated** ([how many](how-it-works.md#the-numbers-in-one-place)), so that an app trying its devices for a moment is not reported as using them.
- **Names are matched whole and can be changed.** A program made to change a face or a voice is known by its exact name, and [the list](how-it-works.md#the-list) is short. The line says it was matched by name and does not show that the program was applied to anything. A renamed program, and one run from its source, carry another name.
- **An app that makes its own sound input is stated like any other.** A call app that takes computer sound through a device of its own maker has that device listed as provided by a program.
- **The macOS app reads them on macOS 26 only.** Every reading was seen working there, the same from a process with no permission for the camera or the microphone as from one with both. None was seen on macOS 15, so there a session lists "Which microphone each app used" and "Cameras" as not covered, and its report states no sound input and no camera. A program matched by its name is stated there too, because it rests on which apps use the microphone and on nothing these readings give.
- **On a Mac, whether a camera that a program provides was in use is not read.** Whether a camera is in use was seen to read truthfully for the built-in camera, which macOS itself provides. It has not been seen for a camera a program provides, where it may also read "in use" while a program only feeds the camera and no app reads it. Until that has been seen on a Mac, the app says of such a camera, and of one whose provider could not be shown to be a part of macOS, that its use is not known. The report then lists "Whether a software camera was on" as not covered, with how long, and says beside it that presenter tools, background tools and a phone used as a webcam are software cameras too. That entry says that such a camera is on the Mac, which is what a presenter tool leaves installed, and not that it ran. The built-in camera is still stated with its own time in use. So a Mac's report does not yet state a camera provided by a program as in use, and does not say that no camera was in use on such a Mac.
- **The macOS app's camera readings were seen from a program run in a terminal, not yet from the signed app.** The app that is released is signed with the hardened runtime and asks for no access to the camera. If macOS gave that app an empty list of cameras, the report would list "Cameras" as not covered and would not say that no camera was in use. One real session with the signed build has still to show the built-in camera's line.
- **On a Mac, an external camera rests on the same reading as the built-in one**, because macOS provides both. It was seen for the built-in camera only.
- **On a Mac, a sound input reached through a combined device is stated as its parts.** macOS names the parts of a combined device among an app's sound inputs and never the combined device, so the report cannot say that an input was reached through one.
- **On a Mac, a phone used as the camera or the microphone is not stated as a phone.** That reading was not seen, so such a sound input is listed as a microphone that could not be identified, and such a camera in use as not covered, with the kind it declares as what could not be read.
- **On a Mac, the speakers are not a sound input.** An app that cancels echo has the speakers among its inputs; the app sends only devices that take sound in.
- **A device an app both listens to and plays into cannot be told from one it only plays into.** Call apps list their speaker beside their microphone to cancel echo, and a device that takes sound in both ways (a headset, a device provided by a program) passes for an input there. Beside another input, the report does not state such a device as a sound input: it says the device was among the devices of the app's sound input and of its sound output. When it is the only device listed, it is stated as the input. An app that cancels echo was seen with the built-in microphone and speakers only; one that plays into a device provided by a program was not seen, and the rule follows from what the speakers showed.
- **An app that listened while no sound input was listed for it is stated as having one of a kind that could not be read**, once that lasted as long as a device takes to be stated. A list that stays empty was not seen; one empty reading, on a change of device, was.
- **A call app was not yet seen through these readings on a Mac.** They were seen with a program written for the purpose, which opened the built-in microphone, a sound input provided by a program and a combined device. Which process a browser or a call app uses the microphone from, and so which name its sound inputs are listed under, is as it is for microphone use.
- **Windows does not read these devices**, and lists both as not covered. A program matched by its name is stated there, as everywhere, and the name a program carries on Windows was not read from a source.

## Focus while nobody is there

- **No app has focus while you are away.** After [a set time](how-it-works.md#the-numbers-in-one-place) with no input from the keyboard or the mouse, the rules count no app as having focus until you touch either again. This is a rule, so it is the same on every system: a host only says how long ago the last input was.

## How the macOS app reads things

The rules are the same on every system, but each host decides how it reads the machine. On macOS today:

- **Safari's web content appears as one shared entry.** Safari and other WebKit apps do their network and audio work through shared system helpers, which Sapiens lists as "Web content (Safari / WebKit)" and cannot attribute to a single app.
- **One system process is left out of microphone use:** the one that listens for the voice assistant's wake phrase, which holds the microphone without anyone using it.
- **"Playing audio" means an app has an audio output running.** A few apps keep one open while silent, and are reported as playing.
- **At the Standard level an AI tool is known only by its name.** No connection is seen there, so a listed tool such as Claude, ChatGPT or Cursor is found when a program of that exact name is in use (not idle), and by nothing else. An AI service used in a browser tab, a tool under another name, and a tool not on the list are not seen at that level. The Full level sees which service each app contacts, whatever the app is called.
- **Parts of macOS are counted, not listed, when they only worked in the background and bear on nothing.** That includes Apple's command-line programs in the system's folders, such as `curl` or `zsh`. A script built from them that contacts a listed service keeps its row and its finding, but at the Standard level, where connections are not observed, such a script that only ran in the background is one of the parts counted. Apple Intelligence and dictation are parts of macOS too: they are listed when they use the microphone or contact a listed service, and counted otherwise. On-device models and Apple's own servers are not on the list of AI services.
- **A program whose location cannot be read may appear under more than one name.** Its windows, audio and connections are then listed on separate rows and are not added up.

## A session cut off before it ends

The report is written when a session ends, and not before. A session cut off before then, because the computer lost power or was forced off, the operating system stopped, or Sapiens crashed or was forced to quit, leaves no report and keeps nothing of what was observed, and the interviewer receives nothing from Sapiens.

- **On macOS**, the app notes when a session started, beside the invitation it holds, and removes the note when the session ends. When it opens and finds the note still there, the getting-ready screen says once that the session that started at that time ended without a report, that the invitation can still be used, and that the candidate should tell the interviewer what happened. The note holds only that time, on the candidate's Mac, so it is no evidence to the interviewer that a session took place or why it ended.
- **On Windows**, closing the console, logging off and shutting down end the session and save its report, if Windows waits long enough for that ([Porting to Windows](porting-to-windows.md#the-user-interface)). The console host keeps nothing of a session before its report is saved, so a session cut off in any other way leaves nothing, and the next run under the same link starts afresh without saying that one was cut off.

## What it does not measure

- It does not judge a person's answers, speech or skill.
- It does not identify who is at the keyboard.
- It does not look at the content of anything.

## Platform support

| System | State |
|---|---|
| macOS 15 and later | Working |
| Windows | A console host and its readings are written and compile for Windows, but have never been run there. Connections are not read, so an AI tool is found only by its name. Camera and microphone devices are not read, and are listed as not covered |
| Linux | The core builds and tests; there is no host |

## Using it fairly

- Tell people before they run it what it observes. [Privacy](privacy.md) is written to be shared.
- Tell the person what the report holds, and show them what it says about their session when they ask. The macOS app shows the candidate when the session ran and what was not covered; the findings are sealed for the interviewer.
- Treat a finding as a reason to ask a question, not as an answer.
