# Sapiens and real-time deepfakes: attack plan and V1, V2, V3

Written from five spike lanes (Mac microphone, Mac camera, Windows devices, tools and load, live reporting), then revised after three reviewers challenged the first draft. Nothing is built. No lane changed the repository.

Marks used throughout:

- **[RAN]** seen on the owner's Mac (macOS 26.5.2, Apple Silicon) during the spike.
- **[DOC]** stated by an SDK header or by vendor documentation, not seen running.
- **[UNVERIFIED]** inferred, or not yet seen.

Three facts frame everything below:

1. **Nothing was run on Windows.** Every Windows statement is code that compiles for Windows plus documentation.
2. **The two central Mac readings have never been seen "on".** No lane was allowed to open a camera or a microphone, so "which device an app takes its microphone from" was empty for all 29 processes, and "this camera is in use" never read 1.
3. **Everything ran on macOS 26.5.2 only.** The app's deployment target is macOS 15.0, and nothing was run there.

---

## 1. The position

- **What Sapiens can give evidence of:** which camera and microphone devices were in use on the computer during the session, whether a program (and which one) provides them, and for how long.
- **What it cannot give evidence of:** that a face or a voice was changed. Noise removal, OBS, presenter tools, phone-as-webcam apps and camera makers' own software leave the same facts.
- **Why the vantage is different:** tools that analyse the received video judge pixels and sound, and lose ground as generators improve. Sapiens sits where a fake made on this computer is plugged in, and reads the plumbing, never the content.
- **What it adds, in one line:** "a camera on this computer was provided by a program while the session ran, and this is the program". A pixel analyser cannot know that.
- **Where it is blind:** when the fake is made off the machine: a second computer through a capture card, a hardware voice changer, a face swap on a phone used as the camera. A reading of "hardware" is therefore never proof that the feed is genuine.
- **How to sell it:** as one layer of evidence, never as a deepfake detector.

---

## 2. The signals

Signal numbers follow the research note. Signal 5 (connections to face or voice cloud services) was **not spiked by any lane** and is in no version. Signal 6 (inventory of what is installed) is **dropped from the report**; see the note under the table.

Sizes cover the whole path of one signal (rules, port, both hosts, report, site, docs), on top of the shared work in the last row. S is days, M is one to two weeks, L is more. All sizes are **[UNVERIFIED, my estimate]**; no lane estimated them. Every Windows size is **unknown until the probes run on a Windows machine**.

| # | Signal | Shows | Does not show | Fooled by, or reads the same as | Verified on this Mac | Still unverified | Size Mac / Windows |
|---|---|---|---|---|---|---|---|
| 1 | An app had a device provided by a program among its sound inputs | That app's input list held such a device for N seconds; names the provider | That the voice was changed; that it was the app's only microphone | A driver that declares itself hardware; a hardware changer; a second computer. Reads the same: noise removal, mixers, audio-interface software, a call app sharing computer sound | [RAN] Devices list with transport, maker, model without the microphone permission; BlackHole reads `'virt'`; a combined device resolves to its parts; a device maps to its driver; 12 to 37 ms per reading | The per-app input list (`kAudioProcessPropertyDevices`) was empty for all 29 processes; whether it is filled for a reader without the microphone permission; macOS 15; what Krisp, Loopback, Wave Link, Voicemod declare | M / unknown |
| 1b | Programs that played sound into that device while the app listened to it | That those programs had the device among their outputs while playing | That the call heard it in place of a microphone; what was played | A tool that fills its device from inside its driver shows no one. Reads the same: music, a shared video, any sound when the system output is that device | Nothing: output lists were empty | Everything | S on top of 1 / unknown |
| 2 | A camera provided by a program was in use on this computer | A program-provided camera was running in some process during the session; names the provider | That a face was swapped; on Mac, **which app read it**, so not that the call used it | A second computer; a face swap on the phone used as camera. Reads the same: OBS, Camo, Iriun, mmhmm, Elgato Camera Hub, Photo Booth reading it while the call reads the built-in camera | [RAN] Cameras and their provider (`'piid'`, `'piie'`) read with camera status `notDetermined`; the built-in camera resolves to an Apple provider | "In use" = 1 never seen; whether it reads 1 when a producer feeds the device and nobody reads it; no third-party camera seen; whether the provider's program path can be found without privilege; what hardware vendors' camera extensions resolve to; legacy plug-in branch | M / unknown, two kinds of virtual camera need two code paths |
| 2b | A program-provided camera and a physical camera were both in use | Both were running at once | Which one the call read. It fits a program re-serving the real camera, and equally the call reading the built-in camera directly | As 2 | Nothing | Whether both read "in use" together | in 2 |
| 2c | No camera on this computer was in use at any second of the session | Zero in-use seconds, when every second was readable | That video came from elsewhere. A camera-off call reads the same | Reading gaps; a provider whose in-use flag does not rise [UNVERIFIED]; screen sharing is video from this computer too | [RAN] The flag reads 0 when idle | Value 1, for any camera | in 2 |
| 3a | A program with a listed face or voice tool's name was running and active | A process with that name ran and was busy | That it was applied to the call, or to anything | Renaming; tools run from source appear as "Python". Reads the same: Voicemod as a soundboard that starts at login | [RAN] Mac app names for Voicemod and the plumbing list, from Homebrew's index; how name matching works | The Windows name the adapter uses (FileDescription) for every product; names of Voice.ai, Akool, VC Client, Magicam, Swapface, Pickle | S / unknown |
| 3b | Graphics processor time used by a program already of interest | A number: N% for a duration | What was computed; Neural Engine work | Cloud rendering; a second computer. Reads the same: OBS encoding, a game, a browser, model training | [RAN] Per-process graphics time readable without admin from the IORegistry, about 10 ms; honest load on this Mac was 37 to 57% with no such tool present | The keys are driver-private; Intel Macs; inside the signed app; thresholds; Windows probe never run | M / unknown |
| 4 | A camera in use carries the USB ID of a generic HDMI capture adapter | A device with a listed ID was in use as a camera | What was plugged into it | Rewritten firmware; branded cards. Reads the same: a DSLR or document camera through the same adapter | [RAN] The USB reading works without permission; this Mac has no USB device to read | Everything on real hardware; the join to the camera list by `locationID` | S to M / unknown |
| shared | Report carrier for fact lines, two-version reading, the two coverage facts, privacy and limits pages | | | | | | M, separate from the rows above |

**Signal 6, dropped from the report.** It reads what is installed, not what ran, which goes beyond what the product says it is. The one example found here (OBS's extension, "activated waiting for user") provides no camera at all. What remains is internal: `/Library/SystemExtensions/db.plist` may be read only to name the container app of a camera that was in use, and only if that works; its format is undocumented [RAN that it is readable].

---

## 3. V1, V2, V3

### V1: which devices were in use, and whether a program provides them (Mac, macOS 26)

**Ships**

- Per app that used the microphone: the input devices it had, each as *declares itself built in / external / a phone*, or *provided by a program*, or *unknown*. A combined device is resolved to its parts.
  - "Built in" is cross-checked in V1 against Apple's own audio driver through the plug-in device list [RAN: works here], so that one kind is not only self-declared.
- Per camera: who provides it and seconds in use (signals 2, 2b, 2c).
- Two name lists in the rules, limited to names read from a source:
  - made to change a face or a voice: **Voicemod only**. Voice.ai, Akool Camera and VC Client are **[UNVERIFIED]** and held for the V2 test machine.
  - plumbing with honest uses: OBS, Streamlabs Desktop, Loopback, Audio Hijack, mmhmm Studio, XSplit VCam, Elgato Camera Hub (Mac names from Homebrew). Noise-removal products are left out.
- Three new "not covered" facts (section 6).
- **No finding of any kind.** V1 states facts in a new part of the report, "Camera and microphone", outside the AI findings (section 5).
- No live flags. The Mac app declares the per-app `flags` field and shows it nowhere [RAN: grep], so a flag has no reader until the live page exists.
- Permission: none is needed to **list** devices [RAN]. Whether the per-app microphone list and camera "in use" read the same without permission is **[UNVERIFIED]**; "no prompt" was judged from logs and an unchanged status, since no lane could see the screen.

**What the report would say** (full list and pairs in section 6)

- "Had a sound input provided by a program: BlackHole 2ch (Existential Audio Inc.)" / 28m 10s
- "A camera provided by a program was in use on this computer during the session: OBS Virtual Camera. Which app read it cannot be seen on a Mac." / 31m 02s
- "The built-in camera was in use at the same time. This fits a program that reads the real camera and passes it on, and it equally fits the call reading the built-in camera directly; a Mac does not show which." / 30m 58s
- "No camera on this computer was in use at any time in the session. A call with the camera off reads the same."

**Must be verified first.** Half a day to a day of the owner's time **[UNVERIFIED]**. Nothing is downloaded, but be clear about what it does to your Mac: **it turns on a third-party camera extension (OBS's, already staged) that stays on until you switch it off, it runs OBS, and it opens your camera and microphone in real call apps.**

*Check A, camera*

1. System Settings > General > Login Items & Extensions > Camera Extensions > OBS: on. If macOS does not offer the toggle, or OBS asks to update, **stop** and move this check to a spare Mac.
2. Run `cmio_probe` and `avf_probe`. Record what the OBS camera declares and its provider (`'piid'`, `'piie'`).
3. Resolve that provider to its program path and run the signature check as a process without privileges (the camera lane's open point T7).
4. In OBS, add the built-in camera as a source in the scene. Then watch three cases with `camera_watch`: OBS feeding and nobody reading; Photo Booth reading OBS's camera; a call app (Meet in Chrome, FaceTime, Discord are installed) at its device picker, its preview, and in a call.
5. Run `camera_watch` twice in each case: from Terminal, and as the launchd job used for `noperm_probe`, which holds no camera permission. Watch the screen for a prompt.
6. Last: switch the OBS camera extension off again in the same settings pane.

*Check B, microphone*

1. Run `mic_route_watch` twice in each case: from Terminal, and through `disclaim_launcher` (no microphone permission). Watch the screen for a prompt.
2. Cases: Meet in Chrome, FaceTime and Discord, each with the built-in microphone, then with the combined device already on this Mac (BlackHole plus built-in), then while sharing computer sound.
3. Record for each: which process is named (a browser may show a helper); whether the list holds the combined device, its parts, or a private combined device that is absent from the device list (Apple's voice processing); whether an app shows a physical and a program-provided input together.

*What V1 does for each outcome*

| Outcome | V1 does |
|---|---|
| Per-app list is filled, with and without permission | Ships as designed |
| Filled only with the microphone permission | Stop and decide: Sapiens asking for the microphone permission contradicts "never audio"; recommend holding the microphone signal |
| Empty in every case | Nothing goes on any app's row. One session line ("A sound device provided by a program was running during the session: X. Which app used it could not be read") plus a "not covered" entry, or hold the signal |
| The list names the combined device, not its parts | The host resolves it [RAN that resolving works] |
| A private combined device that cannot be resolved | That app's inputs are "unknown", listed as not covered |
| A call app shows its own program-provided device beside the microphone | Wording cases (b) and (c) of section 6 apply; without them the signal is held |
| Camera "in use" reads 1 with a producer and no reader | The camera line cannot say "in use"; it becomes "was running", or the signal is held |
| Camera "in use" never reads 1 for the built-in camera in a real call app | Line 2c is never written; cameras are "not covered" |
| The provider's program path cannot be found | That camera is "unknown" and listed as not covered, never "hardware" |

*macOS 15.* No macOS 15 machine is at hand. A virtual machine can settle whether the readings exist there (device list, process list), but has no camera, so it cannot settle "in use". Until a real Mac on macOS 15 passes checks A and B, the app on macOS 15 reports both facts as **not covered**.

**Does not cover**

- Which app reads a camera on a Mac: there is no public API [DOC].
- Who plays into a program-provided microphone (V2).
- The provider rule under a lying extension: it will have been checked against one third-party extension that does not lie about itself. The proof with our own extension is V2.
- Zoom, Teams and Safari **[UNVERIFIED]**: not installed here, and installing them is the owner's call.
- Whether a device that declares itself hardware is hardware.
- Tools run from source, a second computer, a capture card.
- macOS 15, and Windows.

**Windows in V1: probes before code.** A borrowed Windows 11 laptop with a camera and a microphone runs steps 1 to 3 of the Windows probe list (nothing installed). A rented machine is usually virtual and has neither. After those steps, Windows V1 verifies only **listing** and **microphone use per endpoint**. With nothing installed the steps see only hardware, so the "provided by a program" kind stays **[UNVERIFIED]** on Windows until V2's test machine. Camera "in use" on Windows needs the sensor monitor, which is V2. No Windows claim is made at V1.

**Size [UNVERIFIED, my sum; it starts only after checks A and B pass]**

- Mac, rules, report carrier, site, docs, about 23 scenarios: 3 to 4 weeks.
- Reading two report versions everywhere (section 5): about 1 week, counted separately.
- What grows or shrinks: if the per-app list is empty, the microphone signal shrinks to one session line; if the provider path cannot be read, third-party cameras become "unknown" and signal 2 loses most of its value on Mac.

### V2: who feeds it, the first finding, the first live view

**Ships**

- Programs that played into a program-provided microphone (1b).
- The driver or extension behind a device, with its signature.
- Graphics processor time as a number on a row that already has a finding (3b).
- HDMI capture adapters by USB ID (4), and cameras added mid-session.
- Windows: camera use per app, and both halves of a virtual cable.
- The rest of the name lists, once each name is confirmed on the test machine.
- **A finding that is not about AI, under a written rule:**
  - Two device facts never make a finding. A program-provided camera plus a program-provided microphone is one honest setup (a streamer, NVIDIA Broadcast, a presenter tool with noise removal).
  - At least one fact must not be plumbing, and it must be **tied**, not merely present: a listed face or voice program confirmed as the provider of the camera in use, or as the program playing into the microphone the call app listens to.
  - On Mac both ties are **[UNVERIFIED]**: the camera tie needs the provider-to-app mapping (check A step 3), the microphone tie needs 1b, which has never been seen filled. If neither can be read on a Mac, the finding is Windows-only or deferred.
- **First live view:** every 5 seconds the app posts one sealed frame, padded to one fixed size, to an address the organisation runs; a live page reads the latest frame.
  - The live page is on **its own origin** from the start, and gets the reading key by the interviewer's own act (file or paste), as the report page does today. Otherwise a page that can send would share an origin with every stored reading key.
  - The project publishes a small server program for the organisation to run (the **frame store**). No server is run by the project, but this is the first server software the project ships.

**What it says**

- Report: "Programs played sound into that device while this app listened to it" / Voice Tool
- Report: "Graphics processor time used by this program: 62%" / 12m
- Report: "A camera in use carries the USB ID of a generic HDMI capture adapter (534d:2109)"
- Finding label, naming no call: "A listed face or voice program provided the camera in use" (or "…played into the microphone in use"), in the "worth a closer look" family.
- Live page, always shown, finding or not: the camera in use and who provides it, each listening app's input kinds, as of the last frame.
- Live page: "Last frame received 3 s ago. The sender is not verified."
- Live page: "Nothing found so far" only beside those device facts and what is not covered, never alone and never "clear".
- Live page, on silence: "No frame since 10:14:32. This is not a finding and not an all-clear."

**Must be verified first**

- A borrowed Windows 11 machine for the 12-step probe list (real hardware for steps 1 and 11; a virtual machine serves the rest), non-elevated then elevated, plus `gpu-engine-probe`.
- A spare Mac or virtual machine with Krisp, Loopback, Wave Link, Voicemod, Camo, mmhmm, Elgato Camera Hub and a Logitech camera utility: what honest and dishonest tools declare, and what hardware vendors' extensions resolve to.
- **A camera extension of our own**, built from Apple's template (314 lines, compiled here, never run), on that spare Mac, never shipped. Declaring in turn no transport, `'virt'`, `'usb '`, `'bltn'` and "Apple Inc.", it proves which fields an extension chooses and that the provider rule holds when one lies.
- An MS2109 adapter and any USB webcam.
- Graphics thresholds measured on honest call setups (background blur, screen sharing).
- The Mac sender against a frame store, including a network drop, and whether Sapiens' own posts appear in its own report.

Our own extension and the BlackHole already on this Mac stand in for third-party deepfake tools everywhere except learning real products' names, and that happens on the spare machine, not the owner's.

**Does not cover**

- Who is sending live frames. The report key is public, so a script can post "nothing found".
- An organisation with no server.
- Anything flowing back to the app.

**Size:** live reporting about 3 weeks, 2 for Mac alone (the lane's estimate, inferred), plus the separate origin and the frame store as a maintained component, not in that figure. The rest: 4 to 6 weeks **[UNVERIFIED]**, Windows unknown.

### V3: the time-critical case (a bank call)

**Ships**

- Frames vouched for by the operating system (App Attest on Mac), **if it is available at all** (below).
- A short code tying the stream to this call. The live page shows it, the interviewer reads it out, the person types it into Sapiens, the next frame carries it. Sapiens records nothing and hears nothing.
- The final report delivered through the frame store, only if the owner agrees to end "sending it is always your own act" (decision 4).
- Push by WebSocket if 5 to 10 seconds proves too slow.
- Windows only, and as a context line, never a finding: an unlisted program with sustained graphics time while it is the verified reader or provider of the camera the call app uses. Not built on Mac, where "feeds the call" cannot be known.
- Direct WebRTC only if customers without any server turn out to matter. It would roughly double the Rust dependency tree (str0m 91 crates, webrtc 181, against 84 for the workspace today) and still needs STUN and a relay.

**Must be verified first**

- Whether `DCAppAttestService.isSupported` is true for a signed native Mac app. **No lane checked it**, and a reviewer recalls it being false on Mac. If it is false, V3 has no sender verification.
- Who checks the attestation: the organisation's frame store or the live page, never a server of the project **[UNVERIFIED that either can]**. Apple learns that an attestation happened.
- What the Windows counterpart is. None was identified, so the bank case may be Mac only.
- Live sending behind a corporate proxy; the Windows sender on a real machine.

**Does not cover**

- The second computer. Nothing in V3 changes that.
- The code ties a Sapiens instance to someone on the call. It does not show that the call runs on that computer, and a cloned voice reads a code out as well as a real one.

**Size:** unknown until the App Attest question is answered.

---

## 4. Test plan

"Verified" has three levels. A claim on the site needs level 3.

| Level | What it means |
|---|---|
| 1. Rules | Scenario files in `core/fixtures/scenarios` pass in both the Rust and the Swift checker |
| 2. Reading | A probe printed the expected value on a real machine, including from a process without the permission |
| 3. End to end | A real session's sealed report carries the line |

**V1, Mac**

- Level 1, microphone (drafts in `/tmp/sapiens-spike/macos-mic/scenarios/`, to be renamed; "virtual" already means a virtual machine in the code):
  - `call-with-a-built-in-microphone`
  - `call-with-a-software-microphone`
  - `software-microphone-for-a-few-seconds`
  - `combined-device-of-physical-microphones`
  - `combined-device-with-a-software-part`
  - `call-app-with-a-hardware-and-a-software-input` (new, wording case b)
  - `call-app-with-its-own-makers-software-input` (new, wording case c)
  - `declares-built-in-but-not-apples-driver` (new, the rule decides)
  - `microphone-devices-unreadable`
  - `hidden-assistant-that-listens-through-a-software-device`
  - `rehearsal-with-a-software-microphone`
- Level 1, camera:
  - `call-with-the-built-in-camera`
  - `software-camera-behind-the-call`
  - `software-camera-alone`
  - `software-camera-installed-and-never-used`
  - `a-camera-tried-for-a-moment`
  - `camera-declares-built-in-provided-by-a-third-party` (new, the rule decides)
  - `phone-as-the-camera`
  - `no-camera-all-session`
  - `camera-used-for-eight-seconds` (new: no camera line, and no "no camera" line either)
  - `cameras-unreadable-for-part-of-the-session` (new: no "no camera" line)
  - `cameras-could-not-be-read`
  - `presenter-tool-and-a-call` (the honest twin, pins neutral wording)
  - `rehearsal-with-a-software-camera` (new: the file the candidate reads carries no camera list)
- Level 1, names: `voice-changer-holding-the-microphone`, `voice-changer-open-but-idle`, `streaming-program-open-during-a-call`.
- Level 1, regression: all 33 existing scenarios give the same result, `video-call-with-hidden-toolbar` above all. The three that state the environment (`unknown-keyboard-focus`, `blind-spots-are-reported`, `capture-exclusion-unreadable`) gain the new coverage facts, as do the Rust and Swift files that state it.
- Level 1, formats: shared format cases and sealed-report cases for report versions 1 and 2; wording pinned in `core/fixtures/wording/`.
- Level 2: checks A and B of section 3, each from Terminal and from a process without the permission, on macOS 26. Line 2c needs "in use" = 1 seen for the built-in camera in a real call app.
- Level 3: one real session with OBS's camera and the combined device, one with neither.

**V1, Windows (no claim made)**

| Step | Must print |
|---|---|
| 1. `windows-devices-probe cameras`, clean machine | The camera in all three lists, a hardware enumerator in its chain, `IsVirtualCamera` false or absent, no prompt, no camera light |
| 2. `windows-devices-probe audio` | Route A returns an adapter and its properties; route B finds `SWD\MMDEVAPI\<id>` with the adapter as parent; the built-in microphone's chain ends in hardware |
| 3. `camera-use` and `audio` during a call | The call app's process id (or a helper's) as streaming; an active capture session with that process id on the right endpoint |

**V2**

- Level 1: `another-program-plays-into-the-microphone-of-a-call`, `music-player-plays-into-the-software-microphone` (pins neutral wording), `hdmi-capture-device-as-the-camera`, `camera-added-ten-minutes-in`, `face-tool-working-the-graphics-processor`, `heavy-graphics-work-with-no-listed-name`, `graphics-use-unreadable`.
- Level 1, honest twins that must give **no finding**: `streamer-with-software-camera-and-software-microphone`, `noise-removal-and-presenter-tool-in-a-call`.
- Level 2: Windows steps 4 to 12; our own camera extension in its five variants; the adapter; the webcam; the spare-Mac tool survey; checks A and B on macOS 15.
- Level 3: a Mac session against a frame store with a network drop; a test that every frame has the same length whatever was found.

**V3**

- Two machines on different networks; the three browsers.
- An attested frame that a script-made frame fails against.
- Level 1, Windows only: `model-training-with-a-streaming-program-open` gives no finding.

---

## 5. Architecture changes by layer

Adapters report facts; the rules decide. Two decisions must be made before V1 is sized further: **where fact lines live** and **how two report versions are read**.

**Rules (`sapiens-domain`)**

- `snapshot.rs`:
  - `SecondSnapshot` gains `microphone_devices: Vec<MicrophoneDevice>` and `cameras: Vec<Camera>`, both defaulting to empty. (`Source` stays the word for ports.)
  - Each device carries the facts **apart**: the kind it declares, whether its provider is a part of the operating system (the fact `ProcessSource` already gives for apps), whether it is a phone of the same owner, the provider's identifier and maker, `is_part_of_a_combined_device`; a camera also carries `is_in_use`.
  - `Environment` gains `can_read_microphone_devices` and `can_read_cameras`, both required.
  - V2: `graphics_by_app` and `can_read_graphics_use`.
- `judge/`:
  - A new `judge/devices` module derives "provided by a program" from those facts, keeps seconds per device, and words the lines. Nothing goes in `judge/ai.rs`: a device line must not read as support for "Uses AI services".
  - `sample.rs`, `history.rs` and `coverage.rs` grow to carry the seconds and the new kinds.
  - `usage.rs` `privacy_flags`: untouched in V1.
- Lists: the architecture gives lists one home, `listed_ai_tools`. Recommended: a `listed` module with one file per list (AI tools, face and voice programs, plumbing programs, capture adapters in V2), recorded in `docs/architecture.md` and the listed-services test in the same change (decision 6).
- V2: a finding kind that is not about AI. `AiFindingLevel` today is `HiddenAssistant`, `Suspected` and `AiUse`, and `Policy` is AI only.

**Ports (`sapiens-ports/src/driven/mod.rs`)**

- `AudioActivity` gains the microphone devices; `AudioSource::activity` keeps its shape.
- A new port `CameraSource`, with "apps reading this camera" optional: Windows can fill it, the Mac cannot.
- `sapiens-application/poller.rs` copies both across.

**Mac host**

- `System/AudioActivity.swift`: the reader (`mic_route_watch.swift` is its prototype).
- New `System/CameraList.swift`: CoreMediaIO, with AVFoundation only for `isContinuityCamera`. It translates codes to facts and chooses nothing.
- Also: `Core/CoreTypes.swift`, `Observing/EvidenceMonitor.swift`, `MacEnvironment.swift`, the getting-ready checklist and previews (the new required environment facts), `Tests/ScenarioTests.swift`.

**Windows adapters and host**

- `adapter-windows/src/win32/audio.rs` keeps the endpoint with each process instead of merging.
- A new camera module.
- New features of the `windows` crate. V2's sensor callback needs `windows-core` as a direct dependency [RAN: the build fails without it]; that is a change to the reviewed crate list, made together with the architecture test and `docs/conventions.md`.
- V2 live sender: WinHTTP is a feature of the `windows` crate already listed for `adapter-windows`, so it adds no crate if the sender lives there; in `sapiens-windows` it would be a list change.

**Report format**

- **The carrier.** Today an evidence line exists only inside a finding. Recommended: the rules write fact lines into the report outside any finding: a per-app list on `AppOverTheSession` / `AppReport` (microphone devices and their lines) and a session-level "Camera and microphone" list (cameras and their lines). The site renders them and words nothing.
- **Two versions.** `InvitationVersion` knows one version, and the core, the site and both hosts refuse any other. The build waiting at Apple writes version 1. So V1 includes: every reader accepts versions 1 and 2, the site ships that before any app writes version 2, with shared cases for both. The alternative is to hold the new fields for a release where a bump is planned anyway.
- **Rehearsal.** `AppReport::without_what_was_found` empties the per-app microphone devices; it works on one app row, so the session report's own rehearsal path must empty the session-level camera list.
- V2 live: invitation version 2 written only when live is asked for, with a `live` field; a frame document sealed with its own marker and padded to one length; a "report so far" use case in `sapiens_core.h`, which today has begin, observe, learn and conclude.

**Frame store (V2, new component)**

- A small server program the organisation runs: accepts posts, keeps the last frame per invitation for a few hours, serves it to the live page's origin, caps size.
- It lives outside `core/` (or is a crate added to the architecture test), its protocol goes in `docs/formats.md`, and the project maintains it.

**Site**

- V1: the report page renders the new part and reads both versions.
- V2: the live page on its own origin with its own policy; the five existing pages and `site/tests/own-files-only.test.js` stay as they are.

**Docs, per version**

- V1 `docs/privacy.md`, "What the evidence rules read" and "If you are asked to run Sapiens": rows for which sound input devices each listening app had and the kind each declares; the name and maker of a device provided by a program; which cameras exist, who provides them, whether one is in use. Plus: "The camera and the microphone are never opened."
- V2: rows for programs playing into a device, the driver's signature, USB IDs of cameras, graphics time per app; and the live changes of section 7.
- Also `features.md`, `limitations.md`, `formats.md`, `site.md`.

**Where the lanes disagreed, and what was picked**

1. **One word for the kind.** The microphone lane says `virtual`, the others `software`. Picked `software` in code, meaning "provided by a program"; `virtual` already means a virtual machine (`is_virtual_machine`). On the wire it is "combined device", not "aggregate".
2. **What decides it.** The microphone lane classifies by transport type; the camera lane shows transport is self-declared [DOC] and classifies by provider. Picked: neither adapter decides. Adapters send the declared kind and the provider facts apart, and the rules derive the kind, so the judgement is written once and scenarios can test it.
3. **Per app or per device.** Microphones per app, cameras per device with an optional reader list. Kept both; forcing cameras per app would have the Mac adapter invent a fact.
4. **Graphics on Mac.** The camera lane dropped it ("no public API"); the tools lane read it. Both are right: readable [RAN] but driver-private. Picked V2, a number on a row that already has a finding, with a coverage fact.
5. **Does a program-provided camera alone raise a finding?** The camera lane proposed one; the microphone lane said a fact alone raises none. Picked none, and for two device facts together as well: the camera lane's own honest twin gives identical evidence.
6. **Names.** The camera lane sends every camera's name; the microphone lane sends names only for software devices. Picked one stricter rule for both (section 6, rule 6).
7. **The spoken code.** The live lane placed it in V2; it is in V3 here, because it shows only freshness and V2 is already the largest version.

---

## 6. Wording rules

1. State what was read: the device, who provides it, the duration. Never "deepfake", "fake", "detected", "virtual camera detected", "not hardware", "before the call" or "its microphone" where a second input is possible.
2. Every device, name, graphics and USB line carries its pair: the honest uses that read the same, on the line or directly under it.
3. A device fact alone raises no finding, and two device facts together raise none. A finding needs a tied fact that is not plumbing (V2 rule).
4. A fact needs 10 seconds before it is stated. The exception is "no camera was in use": that line needs zero in-use seconds **and** every second readable; otherwise nothing is said.
5. Unknown and unreadable are "not covered", never "provided by a program" and never "hardware".
6. Names. For a device not provided by a program, only its kind is sent: such names carry a person's name ("X's iPhone Camera"). For a device provided by a program, the provider's identifier and maker are sent; its display name is sent only when it equals a name in the rules' lists, otherwise "a device provided by <maker>". A capture adapter is named by its USB ID and the list's own label.
7. Who sees what: device lines are in the sealed report and, from V2, in sealed frames; the candidate's app shows none of them; a rehearsal file carries none. Scenarios pin this.
8. A kind the device declares about itself is printed as a declaration.
9. Graphics time is a number with no verb of intent, and only on a row that already has a finding.
10. On Windows, "no camera was in use" is never written from the sensor monitor alone: its silence cannot be told from a missed reading [DOC].

**Exact lines.** All microphone lines are **provisional** until check B has seen a call app sharing computer sound and Apple's voice processing.

*Microphone, three cases*

- (a) Only a program-provided input: "Took its sound input from a device provided by a program: BlackHole 2ch (Existential Audio Inc.)" / 28m 10s
- (b) A hardware and a program-provided input together: "Had a second sound input provided by a program, alongside a microphone that declares itself built in: BlackHole 2ch (Existential Audio Inc.)" / 28m 10s
- (c) The device is published by the listening app's own maker (same signing team): not stated as a microphone device. **[UNVERIFIED]** that the team of a device's driver can be read for every device; read for BlackHole here.
- Through a combined device: "…through a combined device" is added to (a) or (b).
- Pair, always: "Noise removal, mixers, audio-interface software and recording tools use such a device too; this does not show that the voice was changed."
- Other inputs: "Sound input declares itself built in" / "…external" / "…a phone", duration. Under them, once: "This is what the device declares about itself."
- V2: "Programs played sound into that device while this app listened to it" / names. Pair: "Any program that plays sound while this device is the output is listed; music or a shared video reads the same."
- Only if the per-app reading fails: "A sound device provided by a program was running during the session: X. Which app used it could not be read."

*Camera*

- "A camera provided by a program was in use on this computer during the session: OBS Virtual Camera. Which app read it cannot be seen on a Mac." / 31m 02s
- Pair: "Phone-as-webcam apps, camera makers' own software, presenter and background tools provide such a camera too; this does not show that the face was changed." (Mine, not from a lane.)
- "The built-in camera was in use at the same time. This fits a program that reads the real camera and passes it on, and it equally fits the call reading the built-in camera directly; a Mac does not show which." / 30m 58s
- "No camera on this computer was in use at any time in the session. A call with the camera off reads the same."
- Context: "A phone of the same owner was used as the camera (Continuity Camera)" / duration
- V2: "A camera in use carries the USB ID of a generic HDMI capture adapter (534d:2109)". Pair: "Cameras connected by HDMI, such as a DSLR or a document camera, read the same."
- Windows, only once the per-app reading is verified there: "<App> read the camera provided by <program>".

*Names and load*

- "Carried the name of a program made to change a face or a voice" / duration. Pair: "Matched by name. This does not show that it was applied to the call, or to anything."
  - "Active" for this line means the existing measure for a listed AI tool, 10 seconds not idle (`FEWEST_SECONDS_AN_AI_TOOL_IS_IN_USE_BEFORE_IT_COUNTS`), or 10 seconds in which that program itself used the microphone. Idle in the tray is nothing.
- Context, only under a finding that exists for another reason: "A program that can pass a camera or microphone to other apps was open" / names
- V2: "Graphics processor time used by this program: 62%" / 12m

*Not covered*

- "Where each app's sound input comes from" / "Could not be read, so an input provided by a program goes unseen."
- "Cameras" / "Which cameras exist and whether one was in use could not be read."
- "Whether a device that declares itself hardware is hardware" / "Sapiens reads what a device declares and who provides it."
- V2: "Graphics processor use".

*Live page (V2):* the four lines in section 3.

---

## 7. Honest limits to state to customers

- **A second computer with a capture card.** The fake is made elsewhere and arrives as an ordinary camera. Sapiens sees at most a USB ID, which firmware can rewrite and which DSLR setups share. The same holds for a hardware voice changer and for a face swap on a phone used as the camera. No version closes this, and it is said next to the main claim wherever the claim appears.
- **A device provided by a program is not a deepfake.** Krisp, OBS, Camo, mmhmm, NVIDIA Broadcast and camera makers' software read the same.
- **A device that reads as hardware is not proof of a genuine feed.** In V1 that kind is what the driver declares, except "built in".
- **The Mac cannot say which app read which camera.** A camera in use was in use by something on the computer.
- **"No camera was in use" covers only the seconds Sapiens ran and could read.**
- **Names can be changed**, and tools run from source appear as "Python".
- **Cloud rendering** leaves no name and no load.
- **Graphics figures on Mac rest on driver-private keys** and can vanish with a macOS update.
- **Windows is unverified**, and so is macOS 15.
- **Live frames do not prove who is sending.** Until the sender is attested, anyone holding the link can post well-formed "nothing found" frames. The spoken code does not close this.
- **Live reporting changes five things `docs/privacy.md` says today**, each needing new wording:
  1. "There is no server" becomes: none run by Sapiens; with live reporting, one run by the organisation that invited you, which learns your internet address and when your session runs.
  2. "The report is not sent by Sapiens; sending it is always your own act" stays true for the report in V2, but frames are sent by Sapiens, with your agreement, every 5 seconds. V3's delivery of the report would end it.
  3. "The rules keep their history in memory only and write one thing when the session ends" becomes: with live reporting they also write a sealed frame every 5 seconds.
  4. "It is padded before it is sealed, so its size does not show whether it holds a finding" must hold for frames too: one length, on the clock, never on change.
  5. On the interviewer's side, "the pages make no request that could carry it" stays true only because the live page is on another origin and gets the key by hand.
- **Live reporting weakens one existing protection:** a candidate who puts their own key in the link would see findings as they happen. And an interviewer reacting during the call tells the person something was seen.

---

## 8. Open decisions, each with a recommendation

1. **Do checks A and B on your own Mac?** It enables OBS's camera extension on your Mac until you switch it off (the last step does that), runs OBS, and has you make test calls with camera and microphone on. Nothing is downloaded. **Recommend yes**, with the stop rule: if macOS will not offer the toggle or OBS wants to update, move it to a spare Mac. It unblocks V1 on macOS 26 only.
2. **macOS 15.** **Recommend:** ship V1 with both facts "not covered" on macOS 15 until a borrowed Mac on 15 passes checks A and B.
3. **Where V1's lines live, and the version bump.** **Recommend:** the rules write fact lines into a new "Camera and microphone" part of the report, and readers accept versions 1 and 2, with the site updated first. This is about a week by itself and must not ride on the build now at Apple.
4. **May "no upload" change?** Three separate questions:
   - Frames sent with agreement when the invitation asks: **recommend yes, V2, per invitation, off by default**, for the time-critical case first.
   - The project shipping server software (the frame store): **recommend yes**, small and run by the organisation.
   - The report itself delivered by Sapiens (V3): **recommend deciding later**; it ends "your own act".
5. **Does a listed face or voice program, active, raise a finding in V1?** **Recommend no.** V1 is facts only, the line carries its pair, and the finding arrives in V2 under the tie rule. The tools lane wanted "Worth a closer look" in V1; that is the alternative, at the cost of accusing Voicemod's soundboard users.
6. **One home for lists.** **Recommend** a `listed` module with one file per list, recorded as a rule in `docs/architecture.md`. The alternative is one renamed file holding all lists.
7. **Live transport.** **Recommend** sealed frames to the organisation's own frame store; no WebRTC, no relay run by the project.
8. **Windows.** **Recommend probes before code:** borrow a real Windows 11 laptop for steps 1 to 3, then a spare or virtual machine for the installs. No adapter code and no Windows claim before that.
9. **Hardware and a spare Mac for V2:** an MS2109 adapter, a USB webcam, and a spare Mac or virtual machine for the tool survey and our own test extension. **Recommend yes.** Shipping a camera extension of our own stays dropped: every frame would pass through Sapiens, which is content.
10. **If the per-app microphone list needs the microphone permission.** **Recommend holding the microphone signal** over asking for a permission that reads as "Sapiens listens".
11. **What to claim for Product Hunt and YC today.** **Recommend:** nothing about deepfakes as a feature. After V1 passes level 3 on Mac: "Sapiens reports which camera and microphone devices were in use on the computer during the session, and whether a program provides them. It cannot see a fake made on a second computer." "Deepfake evidence" is the direction; Windows is stated as unverified.
12. **App Attest.** **Recommend** checking `isSupported` on a signed Mac build now; it is an afternoon and decides whether V3 exists in this shape.

Probes and drafts are under `/tmp/sapiens-spike/` in `macos-mic`, `macos-camera`, `windows-devices`, `windows-tools-and-load` and `live-reporting`. `/tmp` does not survive a restart; copy them out before one.

---

## What reviewers raised and what was done

Every problem raised was judged real and is fixed above, except the points below, kept with a reason.

- **"The spoken code is displayed by Sapiens."** Kept the live lane's direction (the page shows it, the person types it into Sapiens): it needs no channel back to the app. The reviewer's substance is taken: Sapiens hears nothing, and the limit is stated.
- **"The 12-step Windows list could not be checked."** Kept: the Windows lane's report gives all twelve steps in order; the README's five commands are the probe's subcommands.
- **"Rename to `gpu_by_app` or `graphics_by_app`."** Picked `graphics_by_app` with `can_read_graphics_use`, to match the report's words.
- **"Drop signal 6 or give it a version."** Dropped from the report; kept only as an internal aid for naming a provider.
- **"Drop the Python rule or restrict it."** Restricted: Windows only, a context line, with its honest twin.
- **Sizes.** No lane produced them, so they stay rough and marked; they now cover the whole path and start after the checks.

Changes worth knowing by name: the camera and microphone lines no longer say "the call", "its microphone" or "not hardware"; "no camera was in use" has its own strict rule; the fallback that put a co-occurrence on an app's row is gone; the V1 name list is down to Voicemod; the finding rule requires a tie; the live page shows device facts whether or not there is a finding, sits on its own origin from V2, and says the sender is not verified; frames are padded; the adapters no longer decide the kind; the version bump, the report carrier, the frame store and macOS 15 are named work.

---

## After the review of the first version

A reviewer read the first version of V1 as merged and reported ten problems. All ten were judged real. What was done, and what is still to be seen on a machine:

- **An output is not stated as a sound input.** The host sends, for each sound input, whether the app also plays into the same device (`isAlsoASoundOutputOfTheApp`). Beside another input the rules state such a device as "among the devices of its sound input, which was among those of its sound output too". Alone, it is the input, which is what was seen with voice processing on BlackHole. **[UNVERIFIED]** with an app that cancels echo on the built-in microphone while it plays into BlackHole: `mic_hold vpio` was not run again, because it opens the microphone and needs the sound output changed. It is level 2 work before release.
- **"No camera was in use" needs a camera that was listed.** With an empty list in every second the report lists "Cameras" as not covered. **[UNVERIFIED]** that the signed build is given the camera list: level 3 (one real session with the Release-signed build) is still to run.
- **An app that listens with no sound input listed** counts as one of a kind that could not be read, from 10 seconds, decided in the rules.
- **Every camera is sent, with `isInUse` null where the reading was not seen to tell the truth** (on a Mac, every camera macOS does not provide). The rules state the built-in camera, never state a camera of unknown use, withhold "no camera was in use", and list "Whether a camera provided by a program was in use" as not covered, with its pair.
- **No device's name is read.** Rule 6 of section 6 said the name of a program-provided device is sent and written when listed. The lists hold names of programs, and the only device names seen (BlackHole 2ch, OBS Virtual Camera) match none, so the field had no use and was removed from the wire, the hosts and the privacy page. A device a program provides is "a device provided by" its maker. Matching device names waits for names read on the test machine (V2), with a list of device names of its own.
- **The list of programs that pass a camera or a microphone on is gone** with it: nothing read it. It returns with the context line of section 6 when a finding exists to hang it under.
- **"Through a combined device" is gone** from the wire and the wording: macOS names the parts and never the combined device, so no host could say it.
- **A match by name is stated apart**, in `programsByName`, on every host, and the site heads it "Programs by name".
- **The lists live in `listed/`**, one file each (decision 6).
- **One word, sound input**, in the rules, the hosts, the site and on the wire.
- **A camera the operating system provides that declares no known kind** is listed with its kind as what could not be read, apart from one whose provider could not be read.
- **A camera provider that was not found is asked about again after a minute**, and getting ready reads no device.

Version 2 of the report changed shape in this round (`soundInputs`, `programsByName`). No released app writes version 2, so no file in the field has the first shape; the site as published must be the one from this tree before an app that writes version 2 is released.
