# Sapiens for Mac: the interface overhaul plan

The one plan the team follows to replace the old time-tracker dashboard with the screens the candidate needs. It starts from the experience-first plan, takes in what the foundation-first plan and the two critiques got right, and resolves every point they raised (Appendix A). It was checked against the tree at `e1090e7`. That commit includes the other agent's work: `UI/CompanyLogo.swift`, `UI/ServiceMark.swift`, `UI/ServiceMarkRow.swift`, `Core/Invitation+Logo.swift`, `Assets.xcassets/ServiceMarks/` (7 marks), `Invitation.logo` and `EvidenceLine.services`. Paths under `Sapiens/` are relative to `apps/macos/Sapiens/`. **New** marks anything that does not exist yet.

**How the report travels has changed since this plan was written.** The report of a session is now sealed to a key in the invitation, saved as `<title> <date>.sapiens`, and sent as the attached file from a mail draft addressed to the interviewer's email, which the invitation requires; the candidate cannot read it, and a rehearsal's report carries no finding. `docs/formats.md`, `docs/privacy.md` and `docs/limitations.md` are the contract. S7 and decision 2 below are corrected for it; anything else here that speaks of a readable report file or of `ShareLink` is superseded by those pages.

**The candidate is not shown the findings (D10, reversed).** The owner decided that the interviewee must not be shown what Sapiens is capturing or finding: showing a candidate live which apps look like hidden assistants, and which behaviour counts, teaches them how to avoid it. The candidate sees a simplified view, and the interviewer reads the findings on the site. Session (S6), rehearsal (S5), the rehearsal report (S7r), the report (S7) and the menu bar panel (M1) were changed for it, and what only they used was deleted (§8). Where this plan still describes live evidence or the report body on the candidate's screens, the sections below say what replaced it.

---

## 1. Goal and principles

**Goal.** One small window whose content follows the session, and a menu bar glyph that shows a session at a glance. Together they take a candidate from the invitation link to a report file they have read and sent. Each screen is drawn from `notes/design.html`, written in its voice, and native to macOS 15 and 26.

**Principles**
1. **Only the candidate uses the app.** The interviewer and the hiring lead decide what the candidate sees (policy, level, logo, minutes) but never see the app themselves.
2. **The product as built beats the design notes where they disagree.** The report is a sealed file the candidate sends and cannot read. Nothing is sent while a session runs. Every designed sentence about "sending", "connected" or "Dana will see" is rewritten.
3. **Views show what they are given.** Screens lay out plain values and call engine or readiness actions. They never read the Mac, never write files, and never derive policy.
4. **Each fact is worded once.** The core words findings and blind spots. Words the site also shows are pinned to it by shared golden fixtures. Words that only one screen says stay in that screen.
5. **A native Mac app first, with the guideline's look on top.** Use system controls, the system's window chrome and system materials. Do not carry over the web's tricks: no painted sheen, no bevelled gradient buttons, no pulsing dot.
6. **Restraint.** One sentence, said once, where it is needed. A row exists only when there is something to say. A window does not jump in size between steps.
7. **Every wave leaves an app that works**, with `scripts/check.sh` passing.

---

## 2. Personas, flows and the state-to-screen map

### 2.1 Personas

| # | Who | Path (screen ids from §3) |
|---|---|---|
| P1 | Candidate, first time, Standard invitation | Before the app (join page, download, Gatekeeper "Open Anyway"): the app cannot show these steps, so W3 puts them on the join page. Open the app once: **S1**. Then the join page's "Agree and open Sapiens" leads to **S2** → Agree → **S3** (Accessibility; checks of the machine) → Rehearse alone → **S5** → End → **S7r** → Back to getting ready. Close the window: the invitation is held. On the day, open Sapiens → **S3** → Start session → **S6** (the window stays open, and the menu bar glyph shows the session) → the session ends → **S7** → Send the report… → Done. |
| P2 | Candidate, first time, Full invitation | As P1. In addition, **S3** shows "Where Sapiens is" if the app is outside /Applications, then the network observer row through each of its states. An invited rehearsal shows that connections are seen. If this Mac cannot run the extension, the row says so and becomes "Will be noted". |
| P3 | Candidate with honest tools (password manager, dictation, editor assistant) | No screen shows apps or findings (D10). **S2** says what is observed and the policy; **S5** checks that Sapiens works on this Mac. Whether an honest tool would be reported is for the interviewer, who reads the report. |
| P4 | Candidate who would rather not | **S2** → "I would rather not use this" → a declining sheet → Close → **S1**. Nothing was observed. |
| P5 | Candidate using VoiceOver, dictation or keyboard only | The same path. Every mark, label and glyph has a spoken label, and every screen works from the keyboard (§5.8). |
| P6 | Candidate returning, or after an update | Open the app → **S3**, which checks everything again: a grant can be lost when the signature changes, and a new extension version can ask for approval again. Nothing from an earlier check is trusted. |
| P7 | Anyone with no invitation (a curious candidate, a hiring lead, a contributor) | **S1** → Rehearse alone (always Standard) → **S5** → **S7r** titled "A session with no invitation" → Done → **S1**. |
| P8 | Someone who opens a bad link | From any waiting state → **S4** → Back, which returns to the earlier invitation or to **S1**. |
| P9 | A link opened during a session or while a report is on screen | The link is set aside. **S6**, **M1** and **S7** say so, and it opens when the candidate leaves the report. |
| P10 | Something changes during the session (display plugged in, Accessibility revoked, rules restarted) | The core adds a not-covered line. The glyph turns Ember, **S6** lists it under "Not covered right now", and **M1** shows it in Ember. The report keeps it, with its duration. |
| P11 | Failures | The session cannot begin → a panel on **S3**. The session ended without a report → a panel on **S3** or **S1**. The report was not saved → **S7** offers "Try again" and "Save it elsewhere…". |
| P12 | Quit, close, log out during a session | Closing the window never ends the session. Quit asks first (**S6q**). Log out or shut down ends the session at once and saves the report. |
| P13 | The minutes run out while the candidate is in another app | The window comes forward without taking focus, and the Dock bounces once, showing **S7** with "It ended on schedule." |
| P14 | After the interview | **S7** → "Remove Sapiens from this Mac…" → **S8**: keep a copy, then remove the extension, the folder and the app. |
| P15 | Contributor building from source | The same screens. On an unregistered Mac, "Cannot be set up on this Mac" is the network row they see. |
| — | Interviewer, hiring lead | No app. Their `level` decides whether P2's rows appear, their `policy` shapes S2, S5 and S7r, their `logo` appears in the asker line, and they receive the file that S7 showed. |

### 2.2 `SessionState` after the overhaul (`App/SessionState.swift`)

| Case | Change |
|---|---|
| `noInvitation` | unchanged |
| `invited(Invitation)` | unchanged |
| `gettingReady(Invitation)` | **new**: the candidate agreed in the app |
| `linkRefused(LinkRefusal, earlierInvitation: Invitation?)` | the reason is typed instead of `String`. `earlierInvitation` is kept, rather than a recursive `returningTo:` state |
| `rehearsing(Invitation?, startedAt: Date)` | gains `startedAt` |
| `inSession(Invitation, startedAt: Date)` | unchanged |
| `finished(CoreSession.ConcludedSession)` | unchanged |

| Transition | From → to |
|---|---|
| `receive(_:)` | `noInvitation`, `invited`, `gettingReady`, `linkRefused` → `invited(new)`. In `gettingReady(i)` with the same `id`, it stays `gettingReady(i)` (the candidate is not asked a third time). It is refused while observing **and in `finished`**. In those states the engine sets the link aside (§7.2) |
| `refuseLink(_ refusal: LinkRefusal)` | the same four states → `linkRefused(refusal, earlierInvitation:)` |
| `dismissRefusedLink()` | `linkRefused` → `invited(earlier)` or `noInvitation` (as today) |
| `agree()` **new** | `invited(i)` → `gettingReady(i)` |
| `backToInvitation()` **new** | `gettingReady(i)` → `invited(i)` |
| `decline()` **new** | `invited` or `gettingReady` → `noInvitation` |
| `beginRehearsal(at:)` | `noInvitation` → `rehearsing(nil, at)`, and `gettingReady(i)` → `rehearsing(i, at)` |
| `beginSession(at:)` | only `gettingReady(i)` → `inSession(i, at)` (it was `invited`) |
| `finish(with:)` | unchanged |
| `endWithoutReport()` | observing → `gettingReady(i)` or `noInvitation` |
| `leaveReport()` | a finished rehearsal under an invitation → `gettingReady(i)`; anything else → `noInvitation` (an invitation is used once) |

### 2.3 State → screen (`App/Screen.swift`, **new**, a pure function with tests)

`enum Screen: Equatable` and `init(state: SessionState, failure: SessionEngine.Failure?)`. It lives in `App/` beside the types it reads. `UI/Screens/SessionWindow.swift` switches on it and does nothing else.

| State | Failure | Screen |
|---|---|---|
| `noInvitation` | none, or `.sessionEndedWithoutReport` after a rehearsal with no invitation (shown as a panel) | **S1 No invitation** |
| `invited` | — | **S2 Invited** (the declining sheet is view-local state) |
| `gettingReady` | none, `.sessionNotBegun` or `.sessionEndedWithoutReport` (shown as a panel) | **S3 Getting ready** |
| `linkRefused` | — | **S4 Link refused** |
| `rehearsing` | — | **S5 Rehearsal** |
| `inSession` | — | **S6 Session** (with **S6q** for quit, **M1** in the menu bar) |
| `finished`, a rehearsal | none or `.reportNotSaved` | **S7r Rehearsal report** |
| `finished`, a session | none or `.reportNotSaved` | **S7 Report** |
| (outside a session, from S7 or the app menu) | — | **S8 Remove** (view-local step) |

---

## 3. Every screen

**Common frame.**
- **Window title:** set with `.navigationTitle`. It is "Sapiens" unless a screen says otherwise ("Rehearsal. Nothing is being sent." on S5). It is drawn as the mark and the words, centred as the toolbar's principal item, in quiet text directly in the title bar: no capsule and no background. macOS 26 puts a glass capsule behind toolbar items, so the item hides it with `sharedBackgroundVisibility(.hidden)` behind the one availability check in `UI/Design/WindowGlass.swift`; macOS 15 draws no background behind it.
- **Content:** 32 pt at the sides, 22 pt at the top, 30 pt at the bottom.
- **`ActionBar` pinned to the bottom:** the text action leading, then a spacer, then the quiet action, then at most one primary trailing. The primary carries `.keyboardShortcut(.defaultAction)` unless it ends or destroys something.
- **Widths:** 720 pt for the whole invitation flow (S2, S3, S5, S6, S7, S7r); 500 pt for screens that stand alone (S1, S4, S8). The height fits the content, and long content scrolls above the action bar. A row that changes state reserves the height of its longest variant, so the window does not grow mid-task.
- **Material:** glass on every screen. Deep glass was for evidence to read (S5–S7r), and no candidate screen shows evidence any more (D10).
- **"Nothing is sent"** is said three times only: on S2 (where consent is given), in the rehearsal titles, and in one clause on S7.
- **Raw reasons** from the core or the system never appear in running text. They go behind a "Details" disclosure with selectable text, so they can be passed on.

Example values: Dana Okafor, Northwind, "Senior engineer interview", Friday 4 December 2026, 10:00, 45 minutes, not allowed.

### S1 No invitation (500, glass)
- The mark (new asset `Mark`, from `docs/assets/mark.png`), 56 pt, top left. This is the one screen it belongs on.
- Display: "Open your invitation link to begin".
- Only when Sapiens is outside /Applications or translocated, one line in the `reason` style: "Sapiens is not in your Applications folder. Move it there, then open it again." It has a text action "Show in Finder" (`AppActions.showAppInFinder`).
- Only with `.sessionEndedWithoutReport`, a `StatementPanel`: "**The rehearsal ended without a report.** Nothing of it was kept." followed by Details.
- Actions: text "Quit Sapiens"; primary **"Rehearse alone"** → `engine.beginRehearsal()`.
- Components: `ScreenFrame`, `ActionBar`, `StatementPanel`.

### S2 Invited (720, glass)
- Asker line: `CompanyLogo(imageData: invitation.logoImageData, side: 28)` (28 pt, as on the site) followed by "Dana Okafor at Northwind is asking" (`small`).
- Display: "You have been invited to a session".
- Sub: "Senior engineer interview. Friday 4 December, 10:00 to 10:45, your time."
- `NumberedSteps`, "What happens next": get ready (what macOS asks for at the invitation's level), rehearse if you like, start when the interview does (how far away it is, and how long it can run). The join page has already given what is observed and never read in full, so the screen keeps one line of it.
- `StatementPanel` *(shared, the site's sentences)*: "**Northwind's policy for this interview:** AI tools are not allowed. When the session ends, Sapiens saves a report as a file on your computer. You read it first, and then you send it to Dana Okafor. Nothing is sent while the session runs."
- Actions:
  - text "I would rather not use this" → the declining sheet;
  - quiet "Read how it works" → `AppActions.open(.howItWorks)` (D3);
  - primary **"Agree and get ready"** → `engine.agree()`.
- **Declining sheet** (a sheet on S2, so the width does not change):
  - Title: "You do not have to use Sapiens".
  - Body *(shared with the join page)*: "Reply to Dana Okafor before the interview and say so. What happens instead is for Northwind to decide with you."
  - Actions: text "Back" (`.cancelAction`); primary "Close" → `engine.decline()` → S1.

### S3 Getting ready (720, glass)
- Asker line: logo, then "Dana Okafor at Northwind".
- Display: "Getting ready". Sub: "About two minutes. You can stop and come back."
- `ChecklistRow`s come from `GettingReadyChecklist` (§6). Each row is a mark, then the subject with its reason, then the state on the right; an Ember state is the action to take. Rows are named by fact, and a row appears only when there is something to say.

  | Row | Shown | Mark · state | Reason |
  |---|---|---|---|
  | Accessibility | always | done · "Granted" / to do · **"Grant"** → `readiness.askForAccessibility()` | "So Sapiens can tell which app has keyboard focus. It does not read what is in the app." Once asked, it adds: "In System Settings › Privacy & Security › Accessibility, turn on Sapiens." |
  | Screen & System Audio Recording | always | done · "Granted" / to do · **"Grant"** → `readiness.askForScreenRecording()`, which calls `CGRequestScreenCaptureAccess()` and opens the pane | "Only so macOS tells Sapiens truthfully which windows hide from screen sharing. Sapiens never captures the screen or reads what is on it." Once asked, it adds: "In System Settings › Privacy & Security › Screen & System Audio Recording, turn on Sapiens, then let macOS reopen it." Missing, it is not a blocker: the session notes "Windows hidden from screen sharing" as not covered |
  | Network observer | Full only | see the table below | "So Sapiens can see which app contacts which service. It never looks inside a connection." |
  | Each condition of the machine the core would note (second display, more displays, mirroring, virtual machine) | when present | not covered · "Will be noted" | the core's `what` as the subject and its live `detail` as the reason *(core)*, for example "A second display" / "Connected. What it shows cannot be known." |
  | Not a virtual machine | when it is not one | done · "Fine" | "Checked automatically." |

  There is **no network row at Standard**: S2's list already says what that level covers, and the candidate can do nothing about it (D8). There is no "One display" row and no closing note.

  The network observer row lists three steps under its reason, from `Wording/NetworkObserverSteps`, each done, now (Ember arrow) or to come: "Move Sapiens to Applications", "Allow the extension in System Settings", "Allow filtering when macOS asks". Under them one line says what macOS is waiting for and the one thing to do; the row reserves the height of the longest. While macOS waits, a quiet "Check again" sits under it, beside the reading every second.

  | `NetworkObserverState` | Mark · state | Step | The line |
  |---|---|---|---|
  | `.checking` | to do · "Checking" | — | — |
  | `.cannotBeSetUp(.notInApplications / .inAReadOnlyPlace)` | to do · **"Move to Applications"** (then "Moving…", or **"Show in Finder"** after a failure) | 1 | "macOS runs the network observer only for an app in the Applications folder." From a disk image or a read-only copy it adds: "Sapiens is running from a disk image or a read-only copy. Once it is moved, use the copy in Applications from now on." The failures and the replacement sheet are in `MoveToApplicationsWording` |
  | `.notSetUp` | to do · **"Set up"** | 2 | "macOS will ask you to allow it in System Settings, with your password." |
  | `.awaitingApproval` | to do · **"Open System Settings"** · Check again | 2 | "macOS is waiting for you to allow it. In System Settings › General › Login Items & Extensions › Network Extensions, turn on Sapiens, then click Done. macOS asks for your password." |
  | `.extensionSwitchedOff` | to do · **"Open System Settings"** · Check again | 2 | "It was switched off. In System Settings › General › Login Items & Extensions › Network Extensions, turn on Sapiens, then click Done." |
  | `.awaitingRestart` | to do · "Restart to finish" | 2 | "macOS finishes setting it up when the Mac restarts." |
  | `.awaitingFilterConsent` | to do · "Waiting for you" · Check again | 3 | "macOS is waiting for you to allow filtering. In its alert, “Sapiens” Would Like to Filter Network Content, click Allow." |
  | `.refused` | to do · **"Ask again"** | 3 | "Filtering was not allowed, so connections will not be observed. Ask again, then click Allow." |
  | `.filterSwitchedOff` | to do · **"Turn on again"** · Check again | 3 | "Filtering was switched off in System Settings. Turn it on again, then click Allow if macOS asks." |
  | `.on` | done · "Ready" | all done | "Rehearse to see it working." |
  | `.cannotBeSetUp(.notPermittedOnThisMac / .unexpected)` | not covered · "Will be noted" | no steps | "It cannot be set up on this Mac, so which services apps contact will not be observed." Details shows the error code, and for `.unexpected` also "Content filters of other apps, such as VPN and security apps, are listed in System Settings › Network." |

- A single `small` line above the actions: "The session can run for 45 minutes. You can end it at any time." When the scheduled start is more than an hour away (before or after), it begins "Scheduled for Friday 4 December, 10:00."
- Failure panels:
  - `.sessionNotBegun`: "**The session could not start.** Nothing was observed." followed by Details.
  - `.sessionEndedWithoutReport`: "**The session ended without a report.** Nothing of it was kept, and this invitation can still be used. Tell Dana Okafor what happened." followed by Details.
  - Either panel has a text action "Dismiss" → `engine.dismissFailure()`.
- Actions: text "Back" → `engine.backToInvitation()`; quiet "Rehearse alone" → `engine.beginRehearsal()`; primary **"Start session"** → `engine.beginSession()`.
  - **Start is always enabled**: interviews get moved, and the report records when the session ran.
  - What it asks first is `Wording/SessionStartQuestion`. Pressed more than an hour before `startsAt`, it asks in a sheet: "The interview starts tomorrow" and "It is on Friday 4 December at 10:00, your time. An invitation can be used once. If you start now, there will be no session left for the interview." The buttons are "Not now" (default and cancel) and the quiet "Start now anyway".
  - At Full, while the network observer still waits for the candidate, the line above the actions adds "You can also start the session without the network observer.", and Start session asks "Start without the network observer?" with "The report will say that network connections were not covered." The buttons are "Not now" (default and cancel) and the quiet "Start without it", which has no key. Far from the schedule, the early sheet adds "The network observer is not on, so the report will say that network connections were not covered."
- Closing the window is "done for now". The invitation is held (D4).

### S4 Link refused (500, glass)
- Display: "This link could not be opened".
- One sentence by `LinkRefusal.reason` *(shared)*:
  - for `unreadable`, `unknownVersion` and `invalid`, the site's `whatIsWrong` and `whatToDo` from `site/assets/invitation-refusal.js`;
  - for `missing`, app wording: "The link that opened Sapiens did not carry an invitation." followed by the site's `SEND_IT_AGAIN` sentence.
- Details: `refusal.problems`.
- Action: primary **"Back to Northwind's invitation"** when there is an earlier invitation, otherwise **"Close"**. Both call `engine.dismissRefusedLink()`.

### S5 Rehearsal (720, glass; title "Rehearsal. Nothing is being sent.")
- A check that Sapiens works on this Mac before the interview. It never shows which apps would be reported or how they are judged (D10).
- Display: "Checking Sapiens on this Mac". Sub: "This shows that a session starts and observes here, and what it would not cover."
- `ChecklistRow`s from `RehearsalChecklist` (`Wording/`, tested). It counts in minutes and never ticks by the second.
  - "The rehearsal started" · "At 10:02." · done, "Done".
  - "Sapiens observes this Mac": before the first second, to do, "Reading its first second." · "Checking"; then done, "Once a second, for 3 minutes so far." · "Working".
  - Before the first second, a placeholder "What it would not cover" · "Known after the first second." · "Checking", so the window does not grow a second in.
  - Then each live not-covered line in the core's words · not covered, "Would be noted"; or, when there is none, "Everything is covered" · "Nothing on this Mac would be noted as not covered." · done, "Fine".
- Action: primary **"End rehearsal"** → `engine.endSession()`.

### S6 Session (720, glass), and S6q
- It is what the window shows after "Start session". The window stays open, and closing it is the candidate's choice. A Dock click or "Open Sapiens" in M1 brings it back.
- It shows only that the session runs, for whom, when it ends, and what is not covered right now (D10):
  - `LiveLabel` "Session running" (a steady Ember dot with its halo, with no animation), then `small` "For Dana Okafor at Northwind".
  - Display: "The session ends at 10:45" (from `engine.momentTheMinutesRunOut`). Sub: "You can close this window. The session goes on until then, or until you end it."
  - Only when something is not covered: `NotCoveredList` headed "Not covered right now", each line in the core's live words, then `small` "If you can, change it. The report says what was not covered, and for how long."
- When a link is set aside: "Another invitation was opened. It opens when you leave the report."
- No app list, no findings, no "nothing found", no evidence wording.
- Action: quiet "End session…" → a sheet: "End the session now?" / "The report will say that you ended it, at 10:31." The buttons are **"Keep the session"** (default and cancel) and "End session" (plain, no shortcut). There is no primary on this screen.
- **S6q** (a sheet raised by the delegate on Quit): "Quitting ends the session" / "The report will say that you ended it, at 10:31." The buttons are **"Keep the session"** (default and cancel) and "End session and quit".

### M1 Menu bar panel (336 pt, glass)
- **No session:** one status line, which is one of "No session", "Invited by Dana Okafor at Northwind", "Getting ready for Dana Okafor at Northwind" or "Your report is ready to send". Actions: text "Quit Sapiens"; quiet "Open Sapiens".
- **Session:** `LiveLabel` "Session running", then a `KeyValueGrid`:
  - For — Dana Okafor at Northwind
  - Ends at — 10:45
  - Not covered — the core's `what` values, or "Nothing". Values new since the first second are in Ember.

  Nothing about apps or findings (D10). Actions: text "End session…" (the same confirmation inline, with "Keep the session" as the default); quiet "Open Sapiens".
- **Rehearsal:** the label reads "Rehearsal", "For" reads "Nobody", and the text action reads "End rehearsal".

### S7 Report (720, glass)
- A simplified report (D9, D10): the file is the core's bytes, unchanged; only the screen is simpler.
- Asker line: logo, then "Dana Okafor at Northwind".
- Display: "The session has ended". Sub: "From 10:02 to 10:45 (CET). 42m 49s observed. It ended on schedule." (or "You ended it."), from `CoverageWording`.
- What was not covered: `NotCoveredList` headed "Not covered", in the core's report wording ("Connected for 12m 00s. What it showed is not known."); or "Everything was covered."
- `StatementPanel`: "Dana Okafor reads the report once you send it."
- File line: "Saved as Senior engineer interview 2026-12-04.sapiens". Under it, what "Send the report" does, replaced by "An email to … was opened with the report attached. It is sent when you press Send there." once the draft has opened, and a quiet line "Or attach the saved file to an email to that address yourself." with a text action "Show in Finder" (`AppActions.showInFinder`).
- **Never shown here:** findings, the app list, the focus lanes, the evidence ledger, the interviewer-only note, any within/outside placement.
- Set-aside link: "Another invitation was opened. It opens when you leave this report."
- **Debug builds only** (here and on S7r, once the file is saved): a quiet line, a dashed "Development build" label and the text action "Read it as the interviewer", which opens the site's report page with the report as the core wrote it, not the sealed file, in the address's fragment. A Release build does not contain it (`#if DEBUG`, held by `scripts/check.sh`); see `docs/building.md`.
- Actions: text "Remove Sapiens from this Mac…" → S8; quiet "Done" → `engine.leaveReport()`; primary **"Send the report…"** → a mail draft addressed to the invitation's `interviewerEmail` with the sealed file attached (`AppActions.openAnEmailDraft`, `System/MailDraft.swift`).
- **`.reportNotSaved`:** the file line reads "The report could not be saved on this Mac." with Details. Actions:
  - quiet "Try again" → `engine.saveReportAgain()`;
  - primary "Save it elsewhere…" → `AppActions.askWhereToSave(suggestedName:)`, then `engine.saveReport(to:)`.
  - Send is offered once a file exists.

### S7r Rehearsal report (720, glass; title "Rehearsal. Nothing was sent.")
- Only coverage (D10): how long it observed, what was not covered, and that everything worked.
- Display: "Sapiens works on this Mac" ("The rehearsal has ended" when the report could not be saved). Sub: the coverage sentence, as on S7.
- `NotCoveredList` headed "Not covered", or "Everything was covered."
- No placement line and no file line; a Debug build adds the development line of S7. With `.reportNotSaved`: "The report could not be saved on this Mac." with Details.
- Actions: quiet "Rehearse again" (`leaveReport()` then `beginRehearsal()`); primary **"Back to getting ready"** (with an invitation) or **"Done"** (without one) → `engine.leaveReport()`.

### S8 Remove (500, glass)
- Display: "Remove Sapiens from this Mac".
- `ChecklistRow`s:
  - "Your reports" (when any exist): "Keep a copy first if you have not sent it." · **"Keep a copy"** → `AppActions.askWhereToSave`, then `removal.keepACopy(to:)`. After that the state reads "Kept".
  - "Network observer" (when installed): "macOS may ask for your password." · "Will be removed".
  - "Reports and rehearsals": · "Will be deleted".
  - "Accessibility": "macOS keeps Sapiens in this list. Remove it in System Settings › Privacy & Security › Accessibility." · "Yours to remove".
- Actions: text "Back"; primary "Remove Sapiens" (no keyboard shortcut) → `removal.removeEverything()`.

---

## 4. Window model and menu bar

**Scenes (`App/SapiensApp.swift`)**
- `Window("Sapiens", id: "sapiens")` replaces `id: "dashboard"`. Its content is `SessionWindow`.
- There is no `WindowGroup`, which would open one window per URL, and no `Settings` scene.
- Scene modifiers:
  - `.windowResizability(.contentSize)`
  - `.restorationBehavior(.disabled)`
  - `.windowBackgroundDragBehavior(.enabled)`
  - `.defaultLaunchBehavior(.presented)`
  - `.defaultWindowPlacement`, centred
- Content: `.toolbarBackgroundVisibility(.hidden, for: .windowToolbar)`, the system title, `.preferredColorScheme(.dark)` (so sheets, panels and the share sheet are dark), and `.containerBackground(for: .window) { WindowGlass(depth:) }`.
- The window corner and shadow are the system's; the guideline's "window corner 22 pt" is amended to say so.
- The W1 spike checks the system title over the hidden toolbar background on 26 and 15. The fallback is `.windowStyle(.hiddenTitleBar)` with a drawn title.

**`App/AppDelegate.swift`** (new, `@NSApplicationDelegateAdaptor`)

| Callback | Behaviour |
|---|---|
| `application(_:open:)` | Calls `engine.receive(link:)`, then `windowRequests.open()`. This replaces `.onOpenURL`, which is unreliable on a single `Window` scene and on a cold launch. |
| `applicationShouldTerminateAfterLastWindowClosed` | Returns `false`, so closing the window never quits and never ends a session. |
| `applicationShouldHandleReopen` | Opens the window (a Dock click). |
| `applicationShouldTerminate` | While observing, returns `.terminateLater`, opens the window and raises S6q. The answer goes through `NSApp.reply(toApplicationShouldTerminate:)`. |
| `NSWorkspace.willPowerOffNotification` | Ends the session at once. Logout and shutdown are never blocked. |
| `applicationDockMenu` | "Session running until 10:45" and "End session…" while a session runs, and "Open Sapiens" otherwise. |

**Opening the window from App code:** `App/WindowRequests.swift` (new, `@Observable`, `func open()`).
- App publishes the request and a view acts on it: an `.onChange` in a view that always exists calls `openWindow(id:)` and `AppActions.activate()`.
- Which view always exists is spike **W1-S1**. The menu bar label may never be created if macOS 26 hides the item.
- The fallback is an AppKit lookup by window identifier, kept in `App/`.

**Reactions to the engine:**
- When the state becomes `.finished` with `endedBy == .schedule`, the window is ordered front without activating, and `requestUserAttention(.informationalRequest)` bounces the Dock once. There are no notifications, because they would be a new permission prompt.
- When a link arrives, the window opens.

**Menu bar: kept and changed**
- **Why it stays:** `docs/privacy.md:7` and `docs/features.md:7` promise it, and the design makes it the in-session mark.
- **Style:** it stays `.menuBarExtraStyle(.window)`. The HIG prefers a menu, but M1 is a status readout with a live label, Ember values and an inline confirmation, which a menu cannot hold. It has two actions, so it does not grow into a second app.
- **Glyph:** the four-ridge mark from `notes/design.html:251-256`, as vector assets (new):

  | Asset | Kind | Used when |
  |---|---|---|
  | `MenuBarGlyphIdle` | template, 55% alpha baked in | no session |
  | `MenuBarGlyph` | template | a session or rehearsal is running |
  | `MenuBarGlyphNeedsYou` | **not** a template, Ember `#F2702F` | a not-covered line appeared after the first second (setup state only, never findings) |

  Template images for the calm states and one deliberate non-template for "needs you" settles the design's contradiction. A spike checks that the baked alpha survives templating.
- **"Needs you":** a not-covered line that was not there in the session's first second. "The connection dropped" no longer exists. At Standard, "Network connections" is there from the first second, so it never raises the state.
  - The first second is kept by `EvidenceMonitor.notCoveredInTheFirstSecond` (new).
  - The rule is `MenuBarGlyphState(coverage:isSessionRunning:)` in `Wording/`, read from `LiveCoverage` alone, and it is tested.
- **The menu bar cannot be relied on** (macOS 26 lets people hide items, and crowded bars hide extras). So:
  - the Dock icon stays (no `LSUIElement`), with its menu and reopen;
  - `docs/privacy.md:7` is reworded: "While a session runs, Sapiens's mark is in the menu bar, and the Sapiens window, from the Dock, shows the session."
- **Accessibility labels:** "Sapiens: no session", "Sapiens: session running", "Sapiens: something new is not covered".

**Commands**
- `CommandGroup(replacing: .newItem) {}`.
- File › "Show Reports in Finder" (`AppActions`).
- App menu › "Remove Sapiens from this Mac…" (disabled while observing).
- Help › "Read how it works".
- Quit goes through the delegate.

---

## 5. Design system in SwiftUI

Everything lives in `UI/Design/`. No other UI file holds a colour, font, size, radius or spacing literal (check rule 3, §10). Every value comes from `notes/design.html`. Anything the app needs that the guideline does not give goes into the guideline amendment (W1, step 0) for the owner. It is never invented in code.

### 5.1 `Palette.swift` (glass only; marble-page colours are left out until something uses them)

| Name | Value | Use |
|---|---|---|
| `marble` | `#F8ECE6` | text on glass |
| `ember` | `#F2702F` | the one accent: not covered, the action to take, "Worth a closer look", the "Likely" fill, the live dot, new blind spots |
| `onGlass` / `onGlassSecondary` / `onGlassTertiary` | marble at 100% / 62% / 38% | primary, secondary, tertiary text. Higher levels under Increase Contrast are **proposed in the amendment** for the owner to set |
| `glassLine` | marble at 10% | hairlines, label borders |
| `onMarble` | `#120D0B` | text on a Marble fill (the primary button, if it is custom; the "Likely" label) |
| `glassFill` / `deepGlassFill` | rgb(10 8 7) at 80% / rgb(7 5 5) at 90% | the two depths |

- No `.red`, `.green` or `.accentColor` anywhere.
- The asset catalogue gains `AccentColor` = Ember, so a stray system tint stays on palette.

### 5.2 `Typeface.swift` (`enum TextStyle`, `View.textStyle(_:)`)

Sizes are the design's macOS sizes, not the site's 15 px. The serif is New York (`design: .serif`) and the sans is SF.

| Style | Font | Colour |
|---|---|---|
| `display` | serif semibold 28, tracking −0.28 | onGlass |
| `title` | serif semibold 20 | onGlass |
| `body` / `bodyEmphasis` | sans 14 regular / semibold | onGlass |
| `sub` | sans 14.5 | onGlassSecondary |
| `reason` | sans 13 | onGlassSecondary |
| `small` | sans 12.5 | onGlassTertiary |
| `label` | sans semibold 12.5 | set by the status label |

### 5.3 `Metrics.swift`

| Group | Values |
|---|---|
| `Spacing` | unit 4, between rows 12, inside a panel 16, window sides 32, window top 22, window bottom 30, between columns 26 |
| `Width` | invitation flow 720, standing alone 500, menu bar panel 336, mark column 24 |
| `Radius` | panel 14; controls are the system's (§5.5); labels use `Capsule` |
| `Mark` | checklist mark 18, label dot 7, hollow dot 6, stroke 1.5, dash [3, 2] |
| `Image` | company logo 28, S1 mark 56 |

### 5.4 Glass: `WindowGlass.swift`, the one material at two depths, with the only `#available` in the app
- `enum GlassDepth { case glass, deep }`, used as a window `containerBackground`.
- **No painted sheen and no painted top highlight.** Those are how CSS fakes glass in a browser, and macOS draws its own window edge. The material and the black tint are the whole glass.
- **Spike W1-S2.** The owner chooses from screenshots taken over a busy, real desktop on macOS 26.5, and on 15 if a Mac is available:
  - **A:** `.ultraThinMaterial` under `depth.fill`. Identical on 15 and 26.
  - **B:** macOS 26 `Rectangle().glassEffect(.regular.tint(.black.opacity(depth.opacity)), in: .rect)`, with A on 15. This is the one `if #available(macOS 26, *)`.
  - **C:** `NSVisualEffectView` with material `.hudWindow`, blending `.behindWindow`, state `.active` and appearance `darkAqua`, with `depth.fill` adjusted on top. This is the system's own dark glass on both systems. It needs an `NSViewRepresentable`, so if C is chosen, `WindowGlass.swift` is a named exception to check rule 1.
  - **Recommendation:** C if it reads right, otherwise A. Liquid Glass is meant for controls, not reading surfaces (D6).
- **Reduce Transparency:** solid black, no material.
- **Where Liquid Glass does appear on macOS 26:** native buttons and the system's own panel chrome, automatically. Nothing else asks for it.

### 5.5 Controls: native first
- Primary: `.buttonStyle(.borderedProminent)` with `.keyboardShortcut(.defaultAction)` where allowed. Quiet: `.bordered`. Text: `.borderless` in `onGlassSecondary`. All use `.controlSize(.large)` in the forced dark appearance. On macOS 26 these become system glass controls.
- **Spike W1-S3:** can the prominent button carry a Marble fill with `onMarble` text (`.tint(.marble)`; the text colour is the open question)?
  - If yes, there is no custom style.
  - If not, one `PrimaryActionStyle` (Marble fill, `onMarble` text, semibold, the system's control corner, padding 9/18, pressed at 85%, disabled at 40%) for the primary only.
- The guideline amendment then records the app's buttons. The design's 10 pt and the site's 7 pt bevel stop being a question for the app (D6).

### 5.6 Components (`UI/Components/`, one view per file, each with `#Preview`s fed by real fixtures)

| Component | What it draws |
|---|---|
| `ScreenFrame` | width, depth, title, content, `ActionBar`; scrolls above the bar |
| `ActionBar` | `ActionBar(text:quiet:primary:)`: the order is fixed, there is at most one primary, and a primary can be marked "no shortcut" |
| `AskerLine` | `CompanyLogo` plus text |
| `Hairline` | 1 pt `glassLine` (instead of `Divider`, which the system tints) |
| `StatementPanel` | a top hairline, 14 pt above, a bold `onGlass` lead-in, then `onGlassSecondary` text. It is not a box |
| `DetailsDisclosure` | selectable text behind "Details" |
| `NumberedSteps` | A heading, then numbered rows with a hairline between: an Ember numeral, a title and one line of detail |
| `ChecklistRow`, `ChecklistMark` | marks: `done` (a filled Marble circle with an `onMarble` check, SF Symbol `checkmark`), `toDo` (a 1.5 pt `onGlassTertiary` ring), `notCovered` (a dashed Ember ring). The state is `small`, or an Ember borderless button when it is the action to take. The row reserves the height of its longest reason. VoiceOver reads "subject, state, reason" |
| `LiveLabel` | the live label: a capsule, padding 4/11, `label` style, Marble text, an Ember dot 7 pt with a 3 pt halo at 25%, **steady**. The finding and "Nothing found" kinds of the former `StatusLabel` were deleted with D10 |
| `NotCoveredList` | a `heading`, then one row per not-covered line (the dashed Ember mark, the core's `what` and `detail`), hairlines between, and an optional `small` note. S6, S7 and S7r |
| `KeyValueGrid` | `onGlassSecondary` labels, `onGlass` values; a value marked as new is Ember |
| `FileLine` | the file name and "Show in Finder" |
| `CompanyLogo` | **the other agent's view, used where it is** (no move), on the palette. `ServiceMark` and `ServiceMarkRow` and the app's copy of the marks were deleted with D10: the marks stay on the site's report |

No watermark on glass, no `GroupBox`, no `Form`, no cards, and no SF Symbols except the two inside the marks (`checkmark`) and the disclosure chevron.

### 5.7 Motion
- A 0.2 s cross-fade between screens, and none under Reduce Motion.
- Nothing else moves: the live label is steady, and the rehearsal's time counts in minutes.

### 5.8 Accessibility
- Every mark, label and glyph has an `accessibilityLabel`. Each checklist row is one element.
- Keyboard: `.defaultAction` on safe primaries, and `.cancelAction` on Back, Not now and Keep the session.
- **Return never ends a session or removes the app.** Focus follows the reading order.
- Reduce Transparency, Reduce Motion and Increase Contrast are honoured (§5.1, §5.4, §5.7).

---

## 6. Structure: folders and files

```
apps/macos/Sapiens/
  App/
    SapiensApp.swift            changed: scenes, commands, environment (engine, evidence, readiness, windowRequests, actions, removal)
    AppDelegate.swift           new
    WindowRequests.swift        new
    AppActions.swift            new: showInFinder(URL), showAppInFinder(), open(SiteLink), askWhereToSave(suggestedName:), activate(), quit()
    Screen.swift                new: state → screen
    SessionEngine.swift         changed (§7.2)
    SessionState.swift          changed (§2.2)
    Removal.swift               new (W9)
  Core/
    CoreTypes.swift             changed: + LinkRefusal, LinkRefusalReason (wire types are mirrored here)
    CoreSession.swift           changed: + restartRules(), notCoveredByTheMachine(_:)
    Invitation+Link.swift       changed: reads {invitation} | {refusal}
    Invitation+Schedule.swift   new: startsAtDate (parses the core-validated startsAt, like Invitation+Logo derives logoImageData)
    Invitation+Logo.swift       other agent's, unchanged
  Observing/
    Readiness.swift             new, @Observable: facts, actions, watching
    ReadinessFacts.swift        new, Foundation only, in the test target
    NetworkObserverState.swift  new, Foundation only, in the test target: NetworkObserverState, NetworkObserverObstacle
    EvidenceMonitor.swift       changed: restarts through the core, notCoveredInTheFirstSecond, no Swift wording; publishes LiveCoverage only (D10)
    MacObservation.swift        changed (W8b): no store, no session periods
    Collectors/FocusCollector.swift    new in W8b (from ActivityCollector): focusedPID and the idle rule only
    Collectors/NetworkCollector.swift  changed: XPC collection and bursts only (no State, no label, no install, no store)
  System/
    NetworkExtensionSetup.swift new: activation, propertiesRequest, filter enable/remove, NEFilterConfigurationDidChange, error codes
    NetworkExtensionFacts.swift new, Foundation only, in the test target: what the system said
    AppLocation.swift           new: isInTheApplicationsFolder, isTranslocated
    SystemSettingsPanes.swift   new: every x-apple.systempreferences URL in one place
    AudioActivity.swift         new in W8a: moved from MediaDeviceCollector.audioActivity
    Permissions.swift           changed: askForAccessibility(), read for polling
  Storage/
    ApplicationFolder.swift     new: ~/Library/Application Support/Sapiens (replaces ActivityStore.directory as the root)
    ReportFiles.swift           changed: + folder(isRehearsal:), copyAll(to:)
    HeldInvitation.swift        new: read, hold, release
  Wording/                      new: Foundation only, in the test target
    InvitationWording.swift     asker line, schedule in words, policy in words, what is observed / never read
    DeclineWording.swift        the decline advice
    LinkRefusalWording.swift
    GettingReadyChecklist.swift
    RehearsalChecklist.swift    the rehearsal's setup check (D10)
    SessionPanelWording.swift
    MenuBarGlyphState.swift
    CoverageWording.swift       when the session ran, how long was observed and how it ended, said to the candidate (D10)
    FailureWording.swift
    DurationInWords.swift       replaces Support/Format.duration (W8b)
  UI/
    Design/      Palette, Typeface, Metrics, WindowGlass, (PrimaryActionStyle if spike W1-S3 needs it)
    Components/  §5.6
    Screens/     SessionWindow, NoInvitationScreen, InvitedScreen, DecliningSheet, GettingReadyScreen,
                 LinkRefusedScreen, RehearsalScreen, SessionScreen, EndSessionConfirmation, QuitConfirmation,
                 ReportScreen, RemovalScreen
    MenuBar/     MenuBarLabel, SessionPanel
    CompanyLogo.swift           other agent's, stays where it is
  Preview Content/
    PreviewFixtures.swift       new: #if DEBUG, decodes core/fixtures by #filePath; under DEVELOPMENT_ASSET_PATHS
  Assets.xcassets/              + Mark, MenuBarGlyph, MenuBarGlyphIdle, MenuBarGlyphNeedsYou, AccentColor
```

**Rules written down in the same waves**
- `docs/architecture.md` folder list: add `Wording/`, which turns published values into the words and order screens show.
- `docs/architecture.md` direction table:

  | Folder | May use |
  |---|---|
  | `UI` | what `App`, `Observing` and `Wording` publish; nothing from `System` or `Storage` directly |
  | `Wording` | `Core` types, `Support`, and the **value types** that `App` and `Observing` publish (`SessionState`, `SessionEngine.Failure`, `ReadinessFacts`, `NetworkObserverState`), never their classes |

- `docs/conventions.md`:
  - Swift takes no third-party dependencies;
  - views name no AppKit or System type, except the listed exceptions;
  - tokens live in `UI/Design/`, and `site/assets/sapiens.css` is the web copy of the same guideline, kept by hand.

**`project.yml`**
- Test sources add `Sapiens/Wording`, `Sapiens/App/Screen.swift`, `Sapiens/Observing/ReadinessFacts.swift`, `Sapiens/Observing/NetworkObserverState.swift`, `Sapiens/System/NetworkExtensionFacts.swift`, `Sapiens/Storage/ApplicationFolder.swift` and `Sapiens/Storage/HeldInvitation.swift`.
- `CFBundle…` gains `SapiensSiteAddress` (D3).
- W10 changes the category to `public.app-category.utilities`.
- W1 checks, on an archive build, that `DEVELOPMENT_ASSET_PATHS` really leaves `PreviewFixtures.swift` out.

---

## 7. Engine and core additions

### 7.1 Core (Rust), each change with its formats doc, shared cases and both ways of calling it
1. **What the machine will leave uncovered** (W2).
   - Domain: `sapiens-domain` `judge::blind_spots::not_covered_by_the_machine(environment: &Environment) -> Vec<BlindSpot>` (new). It is built on `BlindSpots::record` + `right_now()` with keyboard focus and whether windows hide from capture treated as readable and the network as visible, so it returns only the displays, mirroring and virtual-machine spots, in their live words. Permissions and the level have their own rows on S3, so there is no forecast of them and no duplicate.
   - FFI: the JSON glue in `sapiens-ffi`; the C function `sapiens_not_covered_by_the_machine` in `sapiens-core/src/lib.rs`; `sapiens-core/include/sapiens_core.h` (held by `tests/c_header.rs`).
   - Swift: `CoreSession.notCoveredByTheMachine(_:)`.
2. **Typed link refusal** (W1).
   - `sapiens-ffi::invitation_link::invitation_from_link` returns `Result<Invitation, LinkRefusal>`, with `LinkRefusal { reason: LinkRefusalReason, problems: Vec<String> }` and `LinkRefusalReason = missing | unreadable | unknownVersion | invalid`. These are the site's names and the site's `{reason, problems}` shape.
   - The C reply for `sapiens_invitation_from_link` answers `{"refusal": …}` rather than failing.
   - `core/fixtures/formats/invitation-cases.json` gains a `refusal` reason on every refused case, plus link-level cases (a `link` field) for `missing` and `unreadable`. The Rust test, `site/tests/shared-formats.test.js` and a Swift test read the same file, so there is no second fixture.
3. **The network line at Standard as a fact of the level** (W6, D8). When the opening's invitation is at `standard`, or there is no invitation, the "Network connections" detail says so, live and in the report: "Not observed at the Standard level." This replaces "Connections could not be observed throughout…". The judge knows the level from `SessionOpening`.
4. **Restarting the rules without losing the session** (W7). This fixes a bug: today `EvidenceMonitor` calls `session.reset()`, `JudgeSession::reset` drops `opening`, `conclude` refuses with `NotBegun`, and the whole report is lost.
   - Port: `sapiens-ports` `driving::EvidenceSession::restart_rules(&mut self)` (new), implemented by `JudgeSession` and by the test `Recorder` in `sapiens-ffi/tests/protocol.rs`.
   - `JudgeSession` keeps `opening`, starts a fresh `EvidenceJudge`, and remembers the seconds observed before the restart.
   - `SessionReport::of` gains a new parameter, `RulesRestart { seconds_before: u64 }`.
   - The wording sits in `judge/blind_spots.rs` beside the other texts:
     - live: what "The evidence rules", detail "Restarted after an error, 18m 20s into the session. What was seen before then is not in this report.";
     - report: the same, in the past.
   - `secondsCovered` and `timeline` cover the seconds after the last restart. `docs/formats.md` says so.
   - C function `sapiens_session_restart_rules`; Swift `CoreSession.restartRules()`.
   - Tests in `sapiens-application/tests/session.rs`, and a C-interface test that compares both paths.
5. **Durations** (W6, D7): the site's `durationInWords` (`site/assets/report-summary.js:11-20`) takes the core's rule (`1h 05m`). The new `core/fixtures/wording/durations.json` is asserted by a Rust test of `short_duration`, by the site and by Swift.

`isWithinPolicy`, the finding labels and the usage labels stay the core's. The app reads them and never maps them.

### 7.2 Swift engine (`App/`, in the test target)

**`SessionState`:** as in §2.2.

**`SessionEngine` additions:**

| Member | What it does |
|---|---|
| `agree()`, `backToInvitation()`, `decline()` | Forward the new transitions. `agree()` holds the invitation; `decline()` releases it. |
| `var momentTheMinutesRunOut: Date?` | Non-nil in `.inSession`. It equals `startedAt + minutes` (unchanged rule, D5). The schedule timer uses it, so it is computed once. |
| `Failure: Equatable` and `dismissFailure()` | Lets a screen show a failure and let the candidate put it away. |
| `private(set) var linkSetAside: URL?` | `receive(link:)` sets it while observing or in `finished`. `leaveReport()` then receives it, and clears it. |
| `saveReportAgain()` and `saveReport(to: URL)` | Write `reportAsTheCoreWroteIt` unchanged, through `ReportFiles`. |
| `receive(link:)` | Passes `LinkRefusal` to `refuseLink`. |
| `init(…, heldInvitation: HeldInvitation, …)` | Starts in `.gettingReady(held)` when an invitation is held. The hold is released when a real session finishes, on `decline()`, and by `Removal`. |
| `beginOrEndSession()` | Stays until W8b (the fallback dashboard calls it). Until then, from `.invited` it calls `agree()` and then begins. It is then deleted with its test (`Tests/SessionEngineTests.swift:297-309`). |

**`Readiness` (`Observing/Readiness.swift`, new, `@Observable`):**
- `private(set) var facts: ReadinessFacts`.
- Actions: `askForAccessibility()`, `setUpNetworkObserver()`, `openNetworkExtensionSettings()`, `turnOnNetworkObserverAgain()`, `startWatching()`, `stopWatching()`. Taking the network observer off the Mac is `Removal`'s alone (W9), through `System/NetworkObserverRemoval.swift`.
- Watching runs while S3 is visible:
  - a 1-second poll of AX, the machine and the observer;
  - `NSApplication.didBecomeActiveNotification`;
  - `NSApplication.didChangeScreenParametersNotification`;
  - `.NEFilterConfigurationDidChange`.
- It replaces injecting `Permissions` and `NetworkCollector` into views.

**`ReadinessFacts`:** `canReadKeyboardFocus`, `hasAskedForAccessibility`, `canReadWhetherWindowsHideFromCapture`, `hasAskedForScreenRecording`, `networkObserver: NetworkObserverState`, `isInTheApplicationsFolder`, `isTranslocated`, `notCoveredByTheMachine: [BlindSpot]`, `isVirtualMachine`.

**`NetworkObserverState`:**

```swift
enum NetworkObserverState: Equatable {
    case checking, notSetUp, awaitingApproval, awaitingFilterConsent, on, switchedOff, refused, awaitingRestart
    case cannotBeSetUp(NetworkObserverObstacle)
}
enum NetworkObserverObstacle: Equatable {
    case notInApplications, translocated, notPermittedOnThisMac, unexpected(code: Int)
}
```

- It is built by `NetworkObserverState(facts: NetworkExtensionFacts, isInTheApplicationsFolder:, isTranslocated:)`, a pure function with tests.
- `System/NetworkExtensionSetup` fills `NetworkExtensionFacts`:
  - `OSSystemExtensionRequest.propertiesRequest` reads `isEnabled`, `isAwaitingUserApproval` and `isUninstalling`, and it survives a relaunch (today's `needsApproval` does not);
  - `NEFilterManager.isEnabled`, and whether the filter is configured;
  - the `.willCompleteAfterReboot` result;
  - the `OSSystemExtensionError` code. `unsupportedParentBundleLocation` maps to `.notInApplications`; `missingEntitlement`, `validationFailed` and `codeSignatureInvalid` map to `.notPermittedOnThisMac`. The exact refusal of filter consent is checked on the device.
- The extension and `Shared/NetworkIPC.swift` are not changed, so there is no version bump and no re-approval.

**`EvidenceMonitor`:** `private(set) var notCoveredInTheFirstSecond: [BlindSpot]?`, set on the first evidence second and cleared in `start()`. After a core error it calls `CoreSession.restartRules()` (W7). Its Swift-worded "The evidence rules" note is deleted, and that line now comes from the core. Since D10 it publishes `Observing/LiveCoverage.swift` alone (what is not covered now and in the first second); the apps of each second go to the core and nowhere else.

**`HeldInvitation` (Storage):** `Held invitation.json` in `ApplicationFolder`. It holds the invitation JSON only, and `docs/privacy.md` names it.

---

## 8. What is deleted

| Deleted | Wave | Replaced by, or why |
|---|---|---|
| `UI/DashboardView`, `LiveView`, `AppEvidenceView`, `OverviewView` (with `StatTile`, `EmptyNote`), `TimelineListView`, `DevicesView`, `NetworkView`, `PrivacyView` (with `PermissionRow`), `SettingsView`, `MenuBarView` | W8b | S1–S8 and M1. `AppEvidenceView`'s filter and order are ported into `LiveEvidenceWording`, with tests, in W4. Until W8b the dashboard is the `SessionWindow` fallback for states with no new screen yet |
| `SessionEngine.beginOrEndSession()` and its test; the `"dashboard"` id; the red tint; "Open dashboard", "In session today" | W8b (id in W1) | |
| `Storage/ActivityStore.swift`, `ActivityStore+Queries.swift`, `Records.swift`, the 15-second autosave, `MacObservation`'s session periods; an existing `store.json` is deleted once on launch | **W8b, together with the views**, so the privacy doc never promises a delete button that is gone | the record of a time tracker. Only the report and the held invitation are written now |
| `Observing/Collectors/InputActivityCollector.swift` | W8b | it only wrote input samples; the evidence uses `System/InputCounters` |
| `MediaDeviceCollector`: its instance part, `cameraInUse` and the device log | W8b (the static `audioActivity()` moves to `System/AudioActivity.swift` in W8a) | |
| `NetworkCollector`: `State`, `State.label`, `install()`, `remove()` | W3 | `NetworkExtensionSetup`, `NetworkObserverState`, the wording |
| `NetworkCollector`: `record` into the store, `positionInStoreByConnectionKey`, `countOneMoreConnection`, `init(store:)` | W8b | only the evidence burst stays |
| `ActivityCollector` (segments, `detectionSummary`) and `FocusResolver.summary` | W8b | `FocusCollector` |
| `Observing/SessionSettings.swift` | W8b | the constant `secondsWithoutInputBeforeIdle = 120` in `FocusCollector` (D13) |
| `Support/Format.swift` | W8b | `Wording/DurationInWords` (the core's rule) |
| `Charts` and `AVKit` in the `check.sh` import allow-list | W8b | nothing uses them any more |

**Deleted with D10 (the candidate is not shown the findings)**

| Deleted | Replaced by, or why |
|---|---|
| `UI/Components/LiveEvidenceList`, `ReportBody`, `AppRow`, `EvidenceLedger`, `FocusLaneRow`; `StatusLabel` (down to `LiveLabel`) | S5, S6, S7 and S7r show no app and no finding; `NotCoveredList` and `ChecklistRow` |
| `UI/ServiceMark`, `UI/ServiceMarkRow`, `Assets.xcassets/ServiceMarks`, the site test of that catalog | no finding is shown, so no service is |
| `Wording/LiveEvidenceWording`, `EvidenceWording`, `ReportWording`, `RehearsalPlacement`, `RehearsalWording`, `DurationInWords.offsetFromStart` | `RehearsalChecklist`, `CoverageWording` |
| `Observing/LiveEvidence` and the monitor's `apps` and `appsSeenInsideAnAppBundle` | `LiveCoverage`; the core still receives every second for the report |
| The text styles `findingName`, `evidence`, `measure`, and the metrics only those views used | |

**Kept, and why**
- `IdleMonitor`: idle clears the focus sent to the core.
- `FocusResolver`, `InputCounters`, `MacEnvironment`, `WindowList`, `ProcessSampler`, `AppIdentity`, `CodeSignature`: the evidence's inputs.
- `Permissions`: used by `Readiness` only.

**Docs changed in the same waves**
- `docs/features.md:39-51` (the screen table) in W8b.
- `docs/privacy.md`:
  - lines 7 and 10: the menu bar promise reworded; "What's observed" becomes "what Sapiens sees now, in its window and from the menu bar, and the report before you send it";
  - lines 36-51: the record table and *Settings* removed in W8b;
  - the held invitation added in W2;
  - removal described in W9.
- `docs/architecture.md:215-258`: folders, the table, and the closed gaps.
- `docs/limitations.md:26`: the idle constant.
- `docs/building.md:107`.

---

## 9. Who owns the words, and how drift is caught

| Words | Owner | How drift is caught |
|---|---|---|
| Finding labels, usage labels, evidence `seen` / `measure` / `services`, flags, blind-spot `what` / `detail` (live and report), the machine's conditions on S3, the restart line, the Standard network line | **The core** | Shown verbatim with `Text(verbatim:)`. Rust tests and scenarios |
| Policy in words; what is observed (by level) and never read; the decline advice; the link-refusal sentences; durations | **Written twice: `site/assets/*.js` and `Wording/`** | **Golden fixtures** in `core/fixtures/wording/`: `durations.json`, `invitation.json` (lists, policy, decline), and, read by the site only since D10, `evidence.json` and `report-readings.json`. The reports in `report-readings.json` are bytes the core actually wrote: a Rust test regenerates them from scenarios and fails when they are stale. They are read at a fixed `en-GB` locale and the `UTC` zone, with 24-hour clock text. The fixtures are **test oracles**, not runtime sources; the site cannot read them at runtime (`own-files-only.test.js`). Asserted by `site/tests/wording-fixtures.test.js` and `Tests/WordingFixturesTests.swift`. Link refusals are pinned by `invitation-cases.json` |
| Checklist rows, rehearsal placement, panel facts, failure sentences, the start-time line, the glyph rule | **`Wording/`**, app only | Unit tests per branch |
| Headings and button titles that only one screen says | **The screen file**, as literals | They are said once. There is no `Strings` enum, and a String Catalog only if localisation is planned |
| The interviewer-only note ("Only you see this": comparison, question) | **The site only** | A line in `docs/review.md` |
| `NetworkCollector.State.label` | **Deleted** (W3) | — |
| Banned vocabulary in the app | **`scripts/check.sh`** rule 4 | — |

Screens show clock times in the candidate's locale; only the fixtures fix the locale.

---

## 10. Tests and checks

**Swift unit tests** (XCTest, `SapiensCoreTests`, named as sentences)

| File | What it covers |
|---|---|
| `SessionStateTests` | Every transition from every state through `everyState()`, including `agree`, `backToInvitation`, `decline`, the same-id link while getting ready, and `receive` refused in `finished` |
| `SessionEngineTests` | `testAgreeingHoldsTheInvitationAcrossALaunch`, `testASessionCannotBeginBeforeTheCandidateAgrees`, `testTheMomentTheMinutesRunOutIsWhatEndsTheSession`, `testALinkOpenedDuringASessionOpensWhenTheReportIsLeft`, `testALinkOpenedWhileTheReportIsShownIsSetAside`, `testAReportThatCouldNotBeSavedCanBeSavedAgain`, `testAFailureCanBeDismissed`, `testARefusedLinkCarriesItsReason`, `testARehearsalRemembersWhenItStarted` |
| `CoreSessionTests` | `testRestartingTheRulesKeepsTheSessionAndSaysWhatWasLost`; the machine's conditions; refusals from `invitation-cases.json` |
| `ScreenTests` | Every state × failure maps to exactly one screen |
| `GettingReadyChecklistTests` | Level × every `NetworkObserverState` × accessibility × location × machine |
| `NetworkObserverStateTests` | Facts → state, including after a relaunch and for each error code |
| `RehearsalChecklistTests` | Before and after the first second, everything covered, a not-covered line, minutes never seconds |
| `MenuBarGlyphStateTests` | Standard network is not "needs you"; a display plugged in is |
| `CoverageWordingTests` | The coverage sentence, said to the candidate, from reports the core wrote |
| `WordingFixturesTests`, `DurationInWordsTests` | `testEveryDurationIsWrittenAsTheCoreAndTheSiteWriteIt` |

- **Rust:** `not_covered_by_the_machine`, typed refusals, the Standard line, `restart_rules` both ways, `durations.json`, report fixtures regenerated and pinned, `formats_page.rs`.
- **Site:** `wording-fixtures.test.js`, refusal reasons in `shared-formats.test.js`, durations.

**`scripts/check.sh` additions** (each with a line in `docs/conventions.md`)
1. Files in `UI/` name no `NS[A-Z]\w*`, no `AX\w+` and no `CG\w+`, and none of `ActivityStore|NetworkCollector|Permissions|MediaDeviceCollector|IdleMonitor|MacEnvironment|FocusResolver|ReportFiles|NetworkExtensionSetup`. The exceptions are listed file by file with the one symbol each may use: `UI/CompanyLogo.swift: NSImage` (SwiftUI has no image from data on macOS 15), `UI/ServiceMark.swift: NSImage` (asking the asset catalogue whether a mark exists), and `UI/Design/WindowGlass.swift: NSVisualEffectView` (only if C is chosen). Until W8b the old views are on the list too, and the list shrinks to the three entries in W8b.
2. Files in `Wording/` import `Foundation` only.
3. In `UI/` outside `UI/Design/`: no `Color(red:`, `.red`, `.green`, `.accentColor`, `.font(.system(` and no numeric `cornerRadius:`. The other agent's views are moved onto the palette in W1, before this rule is switched on.
4. Banned vocabulary in `UI/` and `Wording/`: "dashboard", "Clock in", "work session", "tracked today", "Suspicious", "Warning", "verified", "cheating", "score", "breach".
5. Exactly one `#available(macOS 26` in the app, in `UI/Design/WindowGlass.swift`.
6. From W8b, `UI/` imports SwiftUI only.

**Previews:** every component and screen, fed by `Preview Content/PreviewFixtures.swift` with real core fixtures, at both depths. They are the owner's visual review, not a test. There are no pixel snapshots, because `ImageRenderer` cannot reproduce behind-window glass and fonts differ between 15 and 26. There is no XCUITest (D14).

**Device checklist** (run where a wave says so, on macOS 26.5, and on 15 in a VM where possible)
- Links: a cold launch, the window open, the window closed, during a session, while a report is shown.
- Closing the window during a session; Quit; logout; the Dock menu.
- Granting and revoking Accessibility while S3 is open (updates within 2 s) and during a session.
- The extension: approve, deny, Don't Allow, switched off in all three System Settings places, a version bump, run from Downloads, relaunched while approval is pending.
- A second display plugged in mid-session (needs you).
- The menu bar item hidden on 26.
- Reduce Transparency, Reduce Motion, Increase Contrast, VoiceOver, keyboard only.

---

## 11. Waves

Every wave ends with:
- `sh scripts/check.sh` passing;
- the app building and launching;
- **`zoner_check` on every changed path under `core/` or `site/`** (zoner does not cover Swift);
- the docs listed for the wave updated;
- the owner may ask for "ultracode: run the five-axis-review workflow" on the wave's paths.

Commits are made only when the owner asks. A wave over about 25 changed files, deletions aside, is split.

**Step 0 (no code, owner):**
- Approve the guideline amendment to `notes/design.html`, drafted for the owner's acceptance. It covers:
  - the report as a file in every screen's words;
  - the new screens S1, S4, S6, S7r, S8 and the sheets;
  - the Full and Standard variants of S3;
  - the glyph states;
  - the window corner as the system's;
  - one width per flow (720 / 500);
  - native buttons;
  - no sheen;
  - logo and marks placement;
  - the Increase Contrast levels.
- Answer D1–D3. The rest can wait for their wave.

| Wave | Scope and files | Done when |
|---|---|---|
| **W1 The look, and the invitation** (first visible change) | `UI/Design/*`; the components S1/S2/S4 need; spikes W1-S1 (window opener), W1-S2 (glass A/B/C screenshots), W1-S3 (prominent Marble button), title bar, glyph alpha; `AppDelegate`, `WindowRequests`, `AppActions`, `Screen`, the `sapiens` window with `SessionWindow`, the **old `DashboardView` as the fallback** for states without a new screen; `gettingReady`, `agree`/`backToInvitation`/`decline` (+ tests); typed `LinkRefusal` (Rust, FFI, `invitation-cases.json`, site test, Swift); `Wording/InvitationWording`, `DeclineWording`, `LinkRefusalWording`, `core/fixtures/wording/invitation.json` + site and Swift tests; S1, S2 + declining sheet, S4; `MenuBarLabel` with the glyph assets (the old `MenuBarView` stays as content); the other agent's views moved onto the palette; check rules 2, 3 (with the old views listed), 5; `docs/architecture.md`, `conventions.md` rows | Opening a link on the device shows the new Invited screen; the four link cases work; closing the window does not quit; the owner has chosen the glass and buttons from screenshots; previews match the amendment |
| **W2 Getting ready, and starting** | `not_covered_by_the_machine` (domain, FFI, C, header test, Swift); `Readiness`, `ReadinessFacts`, `Permissions` polling, `System/AppLocation`; `NetworkObserverState` + `System/NetworkExtensionFacts` + the `propertiesRequest` read (so a relaunch mid-approval is right from the first setup wave), with install still through today's call; `GettingReadyChecklist`; `ChecklistRow`; S3 with Start session and its far-from-the-time sheet; `HeldInvitation`, `ApplicationFolder`, `Invitation+Schedule`; engine `momentTheMinutesRunOut`, `Failure: Equatable`, `dismissFailure`; `docs/privacy.md` (held invitation) | Checklist tests pass; a Standard candidate goes link → agree → getting ready → start on the device; quitting and reopening lands on S3 |
| **W3 The network observer in full** | `System/NetworkExtensionSetup` (activation, filter enable and remove, `NEFilterConfigurationDidChange`, error mapping, restart), `SystemSettingsPanes`; `NetworkCollector` stripped of `State`, `label`, `install`, `remove`; every network row; check rule 1 with its exception list; the join page's "How to get the app" gains Apple's four Gatekeeper steps and the one-hour limit; the invite page's warning on Full while D2 stands | The extension lines of the device checklist pass on a registered Mac; "Cannot be set up on this Mac" is shown on an unregistered one |
| **W4 Rehearsal and live evidence** | `rehearsing(…, startedAt:)`; `LiveEvidenceWording` (filter and order ported, tests); `StatusLabel`, `AppRow`, `EvidenceLedger` with `ServiceMarkRow`, `LiveEvidenceList`; `core/fixtures/wording/evidence.json` (the not-proof line, "Nothing found", "Not covered") with site and Swift tests; S5; S7r reached through the fallback until W6 | A rehearsal on the device shows the candidate's honest tools in the core's words; previews of every label kind |
| **W5 In session** | S6, its end confirmation, S6q; the delegate's terminate and power-off handling; Dock menu and reopen; `SessionPanel` (M1, all states) replacing `MenuBarView` content; `EvidenceMonitor.notCoveredInTheFirstSecond`; `MenuBarGlyphState` and the needs-you glyph; `SessionPanelWording` | Session lines of the device checklist pass: Return never ends a session; a display plugged in turns the glyph Ember; logout is not blocked |
| **W6 The report** | `ReportWording`, `RehearsalPlacement`, `ReportBody`, `FileLine`; S7 and S7r in full; `ShareLink`; `AppActions.showInFinder`; `core/fixtures/wording/report-readings.json` (+ the Rust regeneration test), `durations.json`, the site's `durationInWords` change; the core's Standard network line; focus lanes (D9); `docs/formats.md` | Golden readings pass in Rust, the site and Swift; a P1 and a P2 run on the device give a file that `site/report` shows in the same words |
| **W7 The session's edges** | `linkSetAside` (engine, panel, S6, S7); `saveReportAgain`, `saveReport(to:)`, "Save it elsewhere…"; failure panels with Details; bringing the window forward on a scheduled end; `restart_rules` (port, `JudgeSession`, `SessionReport::of`, blind-spot wording, C, Swift, `EvidenceMonitor`), `docs/formats.md` | Engine and core tests pass; the matching device checklist lines pass |
| **W8a Moves with no change in behaviour** | `System/AudioActivity.swift` from `MediaDeviceCollector`; nothing else | Scenario tests unchanged; the evidence on the device is unchanged |
| **W8b The old interface and the record, together** | Delete every old view, the fallback, `beginOrEndSession`, the store, the records, `InputActivityCollector`, the store parts of the collectors, `SessionSettings`, `Format.swift`; `FocusCollector`; the one-time `store.json` removal; check rules 1 (exceptions down to three), 4, 6; `docs/features.md`, `privacy.md`, `architecture.md`, `limitations.md`, `building.md` | grep finds no `ActivityStore`; a scripted before/after session on the device (editor with an assistant, a call app, a second display) gives the same report; the privacy doc matches the app |
| **W9 Leaving** | `App/Removal` (keep a copy, remove the filter then deactivate, delete `ApplicationFolder`, release the hold, `NSWorkspace.recycle` the bundle, quit; if the bundle cannot be moved: "Drag Sapiens to the Bin"); S8; the app-menu entry; `docs/privacy.md` | On a test Mac: no extension in `systemextensionsctl list`, no folder, no app, and the kept copy survives |
| **W10 Finishing pass** | Accessibility audit; the macOS 15 visual pass; a wording audit against the vocabulary; the amendment finalised; the category changed; a five-axis review of `apps/macos/Sapiens` | The device checklist passes in full; the review has no open findings |

---

## 12. Risks

1. **Full may fail on every unregistered Mac**: development signing, a restricted entitlement, and no notarisation. D2; `.cannotBeSetUp(.notPermittedOnThisMac)` as a first-class state; the invite page warns.
2. **URL delivery and window opening on a single `Window`** are undocumented, and the view that opens the window may not exist when the menu bar item is hidden. Spike W1-S1, the AppKit fallback, the device checklist.
3. **The menu bar item can be hidden on macOS 26.** The Dock icon, menu and reopen, and the reworded promise.
4. **`AXIsProcessTrusted` lags, and grants are lost when the signature changes.** Polling, activation checks, S3 re-checks on every open; the held invitation survives a forced relaunch.
5. **System Settings URLs are undocumented.** One file, tested on 15 and 26, and the path always written beside the button.
6. **Glass looks different on 15 and 26.** Screenshots before choosing; one view; solid black under Reduce Transparency.
7. **`terminateLater` must never block logout or shutdown.** The power-off notification ends at once; covered in the checklist.
8. **Removing the record touches the evidence path** (focus and audio). W8a moves first, and W8b compares a scripted session before and after.
9. **Golden fixtures and locale.** Fixed `en-GB` / `UTC` in the fixtures; the candidate's locale on screen.
10. **Core format changes** (Standard line, restart line, refusal reply) change report contents. Each comes with its doc, fixtures and site validation in one wave.
11. **Brand marks**: trademark terms and brand colours. Template rendering in Marble; the owner checks the terms of use (D11).
12. **No automated UI tests.** Wording tests, previews and the device checklist, accepted on purpose (D14).
13. **Testing on macOS 15 needs a VM**, where Sapiens notes a VM and the extension will not run with a development profile, so 15 coverage of Full is partial.

---

## 13. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| D1 | The design says findings are sent live; the code and site say the report is a file the candidate sends | **Follow the built product**, and retire every live-sending sentence in the amendment (Step 0) |
| D2 | Signing for Full | **Developer ID with notarisation before a real candidate uses Full.** Until then the app says "Cannot be set up on this Mac" and the invite page warns |
| D3 | The site's address in the app ("Read how it works" is on the consent screen) | **An Info.plist key set in `project.yml`, decided before W1.** Consent does not ship without it |
| D4 | Hold the agreed invitation across launches | **Yes**: `Held invitation.json`, released after a real session, on decline and on removal, named in `privacy.md`. Without it, an Accessibility grant that forces a relaunch throws the invitation away, and consent is asked a third time |
| D5 | When a session may start, and when it ends | **Start is always allowed** (a sheet asks only when it is more than an hour before the start); it **ends at `startedAt + minutes`**, so "Ends at" is shown only once it is true |
| D6 | Glass material, and buttons | **The material from the W1 screenshots (C if it reads right, otherwise A), with no Liquid Glass on content, no sheen; native buttons**, with a custom primary only if the spike needs one. The amendment follows the app |
| D7 | One duration format | **The core's (`1h 05m`).** The site changes; pinned in Rust, site and Swift |
| D8 | "Network connections" at Standard | **The core words it as a fact of the level** ("Not observed at the Standard level."); **no row on Getting ready** at Standard |
| D9 | What the candidate's report screen shows | **Superseded by D10: when the session ran and how it ended, what was not covered, the file, sending it, and that the interviewer reads it.** No findings, app list, focus lanes, evidence ledger or placement. The file is unchanged |
| D10 | Live evidence during a real session | **Reversed by the owner: no.** The candidate is never shown what Sapiens captures or finds, live or after, because it would teach them how to avoid it. The window, the rehearsal, the reports and the panel show the session's state and what is not covered; the interviewer reads the findings on the site |
| D11 | The company logo and service marks against "only our own imagery" | **The logo in its own colours at 28 pt in the asker line (S2, S3, S7).** The service marks are no longer in the app (D10); the site's report shows them |
| D12 | The menu bar | **Keep the `.window` panel; template glyph for calm states, a non-template Ember glyph only for a blind spot new since the first second.** The glyph is chosen from setup state only, never from findings |
| D13 | The idle setting and the old record | **A constant of 120 s; no Settings; delete an existing `store.json` once**, with a line in the release notes |
| D14 | Removal, and UI tests | **Removal offers "Keep a copy" first, then removes the extension, the folder and the app. No UI or snapshot test target now** |

---

## Appendix A: how every critique point was resolved

**Critique 1 (the owner's review)**

| Point | Resolution |
|---|---|
| 1a sheen and painted highlight | Accepted: removed (§5.4) |
| 1b site's bevelled buttons | Accepted: native controls, with a spike for a Marble primary (§5.5, D6) |
| 1c glass A against B without looking | Accepted: A/B/C spike over a real desktop; C is an exception file if chosen |
| 1d a component library first | Accepted: W1 builds real screens (S1, S2, S4) and lifts components from them; later components arrive with their screens |
| 1e breathing halo | Accepted: steady |
| 1f the window changes size | Accepted: 720 for the whole flow, 500 for screens that stand alone, declining as a sheet, rows reserve their longest height |
| 2a "Nothing is sent" ten times | Accepted: three times |
| 2b S1 too much | Accepted: the mark, one line, Rehearse alone, Quit. A location line appears only when needed (from 4.3) |
| 2c Declining as a screen that quits | Accepted: a sheet; Close returns to S1 |
| 2d S5 Ready | Accepted: removed; S3 carries Start session |
| 2e notes under the rows, the menu bar settings line | Accepted: both removed |
| 2f error screens | Accepted: a display, one sentence, the action, and Details |
| 2g Finished sub-lines and the rehearsal tense | Accepted: the wording as proposed; "Nothing was sent." once it has ended |
| 2h rows named by category | Accepted: named by fact; no "One display" row |
| 3a Standard network row | Accepted: no row; the core words the report line as a level fact (D8) |
| 3b Return ends a session | Accepted: "Keep the session" is the default everywhere |
| 3c consent asked three times | Accepted: the invitation is held (D4) |
| 3d the start window | Accepted: Start is always enabled, with a sheet only far from the time; it ends at `startedAt + minutes`, so "Ends at" is true (D5) |
| 3e a finding without its limits | Accepted: the site's not-proof line under every finding |
| 3f the window closes on Start | Accepted: it becomes S6, with no sentence |
| 3g ticking rehearsal time | Accepted: minutes |
| 4.1 focus lanes | Accepted: on S7 (D9) |
| 4.2 a link while Finished | Accepted: set aside, and opened when the report is left |
| 4.3 location at Standard | Accepted: a line on S1; at Full the S3 row stays because it is required |
| 4.4 site address | Accepted: D3 before W1 |
| 4.5 a pending approval across a relaunch | Accepted: `propertiesRequest` in W2 |
| 5 logo size, `ServiceMarkRow`, the NS rule, system colours, no move, the blocker gone | All accepted. The other agent's work is committed, so W1 restyles their views in place |

**Critique 2 (five axes)**

| Point | Resolution |
|---|---|
| §0 claims (the blocker, four files, the logo decode, failing rules, durations, restart placement, FFI crates, `{reason, problems}`, one fixture, `NetworkExtensionSetup`, previews outside UI) | All accepted as written in §6, §7 and §10 |
| DRY-1 durations | Accepted: one format, the core's (D7), pinned in three languages |
| DRY-2 placement copied into Swift | Accepted: placement only on S7r from `isWithinPolicy`; the live panel states the policy only |
| DRY-3 foundation D6 against D14 | Accepted: no placement on S7 |
| DRY-4 duplicated getting-ready lines | Accepted, in a different form: the core returns only the machine's conditions; permissions and level have their own rows, so there is no forecast and no filtering of English |
| DRY-5 refusal fixture | Accepted: `invitation-cases.json` extended |
| DRY-6 a parallel level enum | Accepted: `StatusLabel.Kind.finding(FindingLevel)` |
| ARCH-1 `Reading/` breaks the table | Accepted: `Screen` lives in `App/`; the table names the value types `Wording/` may read |
| ARCH-2 value types in the test target | Accepted: `ReadinessFacts`, `NetworkObserverState`, `NetworkExtensionFacts` in their own files |
| ARCH-3 first-second blind spots | Accepted: `EvidenceMonitor.notCoveredInTheFirstSecond` |
| ARCH-4 who opens the window | Accepted: `WindowRequests` |
| ARCH-5 Finder and links | Accepted: `AppActions` |
| ARCH-6 listing the disk in a view | Avoided: S1 shows no last report; File › "Show Reports in Finder" goes through `AppActions` |
| ARCH-7 the start-window rule | Resolved: the engine enforces no window. The far-from-the-time sheet is a UI confirmation worded in `Wording/` from `startsAtDate` |
| ARCH-8 restart wording in Observing, and the lost report | Accepted: the core restart in W7, placed in the domain |
| Scope: recursive `returningTo:` | Accepted: `earlierInvitation` kept |
| Scope: `HeldInvitation` | **Rejected.** It is kept, because an Accessibility grant can force a relaunch mid-setup, and a third consent becomes a click-through (critique 1, 3c) |
| Scope: readings before screens; a big-bang wave | Accepted: wording arrives with its screen; the waves are split |
| Scope: no "Done" on Finished | Accepted: a quiet "Done" |
| Scope: unused import allowances | Accepted: dropped in W8b |
| Naming: `Wording/`, `gettingReady`, `GettingReadyChecklist`, `MenuBarGlyph`, one name for the label (`StatusLabel`), `startsAtDate`, `momentTheMinutesRunOut`, "What Sapiens sees now" | All accepted |
| Tokens invented or moved | Accepted: values only from the guideline; new ones go into the amendment |
| §6 the privacy gap between waves | Accepted: the record and the views go together in W8b |
| §6 the foundation W1 check failing | Accepted: the other agent's views are restyled before rule 3; rule 1 has exceptions |
| §6 zoner per wave | Accepted: in every wave's checks |
| §7 comments | Accepted: names, not comments; rationale in the amendment |
| §8 the quit reason | Accepted: `terminateLater` + `willPowerOffNotification` |
| §8 runtime source against oracle | Resolved: the fixtures are test oracles |
| §8 `LinkRefusal` placement | Accepted: in `CoreTypes.swift` |

---

## 14. Guideline amendment (draft for the owner)

What the app does where `notes/design.html` is silent or says otherwise. It was written from wave 1 as built, and W10 applied it to `notes/design.html`, in its section "The app as built".

**Glass (D6, spike W1-S2): candidate A.** One material at two depths: `.ultraThinMaterial` under the guideline's black fill (rgb 10 8 7 at 80%, rgb 7 5 5 at 90% where there is evidence to read), solid black under Reduce Transparency. No sheen, no painted edge, no Liquid Glass on a reading surface. The three candidates were drawn to PNG over the guideline's backdrop (`glass-candidate-a.png`, `-b.png`, `-c.png`, `-c-drawn-by-appkit.png`), and chosen by this plan's criteria:
- **A** reads as the guideline's warm black: the backdrop is felt and not read, the type is crisp, and it is the same on macOS 15 and 26. It is pure SwiftUI, so it needs no exception to the rule that views name no AppKit type, and no `#available` at all.
- **B** (Liquid Glass tinted black) let the backdrop through so strongly that the text over the statue could not be read. Liquid Glass is made for controls; on a reading surface it fails the first criterion. It would also differ between 15 and 26.
- **C** (`NSVisualEffectView`, `.hudWindow`) cannot be drawn by `ImageRenderer` at all, so no screen on it could ever be reviewed from a PNG; drawn through AppKit it is a cold, neutral black that loses the marble warmth, and it needs a named exception file.
- Caveat for the owner: a PNG draws the material over the backdrop inside the image, not over a real desktop behind the window. The choice should be confirmed once on the device, over a busy desktop, on 26.5 and on 15.

**Buttons (spike W1-S3): native.** The primary is `.borderedProminent` tinted Marble; on macOS 26 the system already sets its title in near-black, and `onMarble` is given explicitly for 15. The quiet action is `.bordered`. The text action is a plain button in `onGlassSecondary`, as the guideline's `btn.text` (no background, regular weight). No custom button style exists. The design's 10 pt and the site's 7 pt button corners are not used by the app: the system's controls keep their own shape.

**Window.** The corner and shadow are the system's, not 22 pt. One width per flow: 720 pt for the invitation flow, 500 pt for a screen that stands alone (no invitation, a refused link, removal) and for sheets. The title bar is the system's, with the screen's title centred in it as quiet text beside the mark, never in a capsule or on a background.

**The mark on the first screen** is the mark in Ember, as `site/assets/mark-on-glass.png` already shows it on glass: the mark's own orange is too dark on black, by the guideline's own rule.

**Two text styles taken from the designed screens.** `heading` (sans semibold 12.5, Marble at 62%) for the headings of the two columns on the invitation, and `listItem` (sans 13.5) for their items, as in the guideline's `.cols`.

**Focus lanes on the report (D9)** were built from the report page's `.lanes` and deleted with D10: the candidate's report shows no app. The site's report keeps them.

**Increase Contrast, built with the proposed values.** Secondary text at 80% and tertiary at 62% (from 62% and 38%), and hairlines at 22% (from 10%). The owner may change the values.

**The company logo (D11)** in its own colours at 28 pt beside the asker line on the invitation, getting ready and the report. The app shows no service mark since D10.


**The menu bar glyph** is the guideline's four ridges as vector templates: 55% alpha baked in when there is no session, full when a session runs, and one non-template Ember glyph for something not covered that was not there in the first second. In the PNG the baked alpha survives templating; it is still to be checked in the real menu bar.

**Wording that changed on the site.** The refused-link sentence for an unknown version reads "This invitation was made for a different version of Sapiens." on the join page too, so the app and the page say the same sentence (it said "from the one this page understands", which is wrong inside the app).
