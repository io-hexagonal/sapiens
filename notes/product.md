# Sapiens as a product

Working notes on how Sapiens becomes something a company can use, written before any of it is built. **What was built differs where the report is concerned:** there is no live connection and no signed report. The report of a session is sealed to a key the interviewer's browser makes with the invitation, the candidate cannot read it and sends it as a file from a mail draft, and a rehearsal's report carries no finding. Where these notes say otherwise, including "Nothing is hidden from the candidate", `docs/formats.md`, `docs/privacy.md` and `docs/limitations.md` are right and these notes are history. They answer three questions first (what happens when a company gets Sapiens, what happens when it invites a candidate, what happens when the candidate arrives), then cover integrations, the trust problem, what to change in the macOS app, and what is still open.

The constraints these notes are written under:

- **No website and no domain.** A GitHub repository and a GitHub Pages site.
- **No running costs.** No server, no database, no paid service, until there are paying customers.
- **The buyer is a business** that hires and wants to know whether candidates are using hidden AI assistance in interviews.
- **The code is open source** under the AGPL, with a commercial licence for companies that want to embed it.

## The short version

Sapiens can be a complete product with nothing but static pages and the app, because the two sides never need a server between them:

1. The company makes an **invitation** on a static page. The invitation is a link.
2. The candidate opens the link, reads what will be observed, installs the app, and runs it during the interview.
3. During the interview the app sends its **report** straight to the interviewer's browser, over a direct encrypted connection between the two computers.
4. The interviewer watches it on another static page, which checks that it is genuine. If no direct connection can be made, the report travels as a file.

Everything is computed on the two people's own computers. GitHub Pages only serves the pages.

## Decisions taken

These were open questions in the first draft and are now settled.

| Question | Decision |
|---|---|
| Default policy on AI tools | There is no default. The interviewer chooses when making the invitation: not allowed, allowed if disclosed, or allowed. |
| Who holds the report | It goes to the interviewer automatically. The candidate agrees to that before the session starts and can see what is being sent, but does not get to withhold it afterwards. |
| Live or after | Live, over a direct connection between the candidate's app and the interviewer's page. No server of ours. |
| Rehearsal | Yes. A candidate can run a practice session alone and see what would be reported. |
| What only the interviewer sees | The interviewer's page adds help for reading the evidence. The candidate sees the evidence itself. |
| The timeline | An app-level timeline stays: which apps were in use, and when. Window titles, page addresses, screenshots and recordings go; they have been removed from the macOS app. |
| Notarisation | Out of scope for now, because of a problem with the Apple developer account. |
| The name on the build | An individual's, for now. |
| How much to say about limits | Say them as specific facts in the report when they apply, not as general disclaimers. |

The hardest part of the product is not any of those steps. It is that the company has to trust a report produced on a computer the candidate controls. That gets its own section below, because it decides what Sapiens can honestly promise.

## Who is involved

| Person | Wants | Fears |
|---|---|---|
| **Hiring lead** (buys it) | Confidence that interviews measure the candidate | Legal exposure; candidates dropping out; a tool that cries wolf |
| **Interviewer** (uses it) | To run the interview without becoming an investigator | Having to accuse someone on thin evidence |
| **Candidate** (runs it) | A fair interview, and to not be spied on | Surveillance; being wrongly flagged; installing something invasive |

The candidate is not the customer, but the product fails if candidates will not run it. Every decision below is checked against the third row.

## User stories

**Hiring lead**

- As a hiring lead, I want to set up Sapiens for my team in minutes without a contract or an account, so I can try it on real interviews this week.
- As a hiring lead, I want each interviewer to choose the policy in the invitation (AI tools not allowed, allowed if disclosed, or allowed), so candidates know the rules before they agree.
- As a hiring lead, I want to know exactly what is collected from candidates, so I can answer legal and candidates' questions truthfully.

**Interviewer**

- As an interviewer, I want to add Sapiens to an interview by pasting one link into the calendar invite, so my process does not change.
- As an interviewer, I want the result to reach me by itself during the call, so I do not depend on the candidate to send it.
- As an interviewer, I want a one-page result I can read in a minute, so I know whether there is anything to follow up on.
- As an interviewer, I want the result to tell me what it could not see, so I do not mistake "nothing found" for "nothing there".
- As an interviewer, I want guidance on what to do with a finding, so I ask a question instead of making an accusation.

**Candidate**

- As a candidate, I want to see who is asking, what will be observed and for how long before I install anything, so I can decide.
- As a candidate, I want to see exactly what is being sent about me, while it is sent, so nothing is said about me that I cannot see.
- As a candidate, I want to try it alone first, so I know what my own setup will look like before it counts.
- As a candidate, I want the observation to stop when the interview ends, and to remove the app completely afterwards.
- As a candidate who uses a password manager, a dictation tool or an editor with a coding assistant, I want to know these will not get me accused.
- As a candidate who is not comfortable installing it, I want to be told what the alternative is.

## Flow 1: a company gets Sapiens

There is nothing to buy and nothing to sign up for. "Getting" Sapiens means reading the page and making a first invitation.

```mermaid
flowchart TD
    A[Hiring lead lands on the GitHub Pages site] --> B[Reads: what it observes, what it cannot see, what a finding means]
    B --> C[Opens the invitation builder, a static page]
    C --> D[Enters company name, interview title, date and length, and chooses the policy on AI tools]
    D --> E[The page creates a key pair in the browser and keeps the private half on this computer]
    E --> F[The page shows an invitation link and suggested wording for the candidate]
    F --> G[Hiring lead pastes the link into the calendar invite or email]
```

What the company needs to do once, and what it never needs to do:

| Once | Never |
|---|---|
| Decide its policy: is AI assistance forbidden, or allowed if disclosed? | Create an account |
| Decide what happens when a candidate declines | Install anything on its own computers |
| Have counsel look at the consent wording for its jurisdictions | Send candidate data to us. We never receive any |

The policy matters more than it seems. If AI tools are allowed, "Uses AI services" is not a finding worth reporting, and only the hidden-assistant level is. The invitation should carry the policy so the report can be read against it.

## Flow 2: the company invites a candidate

The invitation is a link to the GitHub Pages site with everything after a `#`. Browsers do not send that part to the server, so even GitHub never sees who is interviewing whom.

```mermaid
sequenceDiagram
    participant I as Interviewer
    participant P as Invitation page (static)
    participant C as Candidate
    I->>P: company, interview, time window, policy
    P-->>I: invitation link + wording to send
    I->>C: calendar invite or email containing the link
    Note over I,C: The link holds: who is asking, when, the policy,<br/>a one-time code, and the company's public key.<br/>Nothing is stored anywhere.
```

The wording sent with the link is part of the product. It should say, in the company's voice: what Sapiens is, that it is open source and can be inspected, what it observes and what it does not, that the candidate will see the result first, and what to do if they would rather not use it.

## Flow 3: the candidate arrives

```mermaid
flowchart TD
    A[Candidate opens the link] --> B[Landing page shows: who is asking, when, what is observed, what is not, the policy, and that the report goes to the interviewer as the session runs]
    B --> C{Willing?}
    C -->|No| D[Page shows how to tell the company and ask for the alternative]
    C -->|Yes| E[Downloads Sapiens and opens the invitation in it]
    E --> F[App repeats the request and asks for consent]
    F --> G[Pre-flight: permissions, displays, virtual machine, what cannot be seen]
    G --> R[Optional rehearsal: a practice session that is sent to nobody]
    R --> H[Candidate starts the session, or it starts at the scheduled time]
    H --> I[The app connects to the interviewer's page and sends the evidence as it is gathered]
    I --> J[A quiet status in the menu bar. The candidate can open what is being sent at any time]
    J --> K[Session ends at the scheduled time or when the candidate ends it]
    K --> O[App offers to remove itself and its data]
```

Design rules for this flow:

- **Consent is asked twice**, once on the page before download and once in the app before the session, because the first is easy to click through. Both say plainly that the report goes to the interviewer automatically.
- **Pre-flight happens before the interview, not during it.** A candidate should find out about a missing permission the day before, not while the interviewer waits.
- **Rehearsal removes the fear.** A practice session shows the candidate exactly what would be reported about their own setup, and sends nothing.
- **Nothing is hidden from the candidate.** They can open the evidence being sent at any moment. What they cannot do is hold it back after the fact: a report the candidate can withhold tells the interviewer little.
- **Ending early is the candidate's right, and is visible.** The interviewer sees that the session ended and when.
- **Leaving is clean.** One action removes the app, its extension and its data.

## Flow 4: the interviewer follows the session

```mermaid
flowchart TD
    A[Interviewer opens the session page from the invitation, before the call] --> B[The page waits for the candidate's app]
    B --> C[Connected: the page checks the app is the one that was invited]
    C --> D[During the call: session running, what cannot be seen, findings as they appear]
    D --> E[After the call: the full report stays on the page and can be saved]
    E --> F{Anything to follow up?}
    F -->|No| G[Done]
    F -->|Yes| H[Evidence for each finding, in plain words, with help for reading it]
    H --> I[Guidance: ask the candidate about it. A finding is a reason for a question]
```

The report should fit on one screen:

- **Coverage:** the session ran from 10:02 to 10:47; a call app was in use for 44 of those minutes.
- **Not covered:** a second display was connected; the network could not be observed.
- **Findings:** none, or each one with its evidence.
- **Timeline:** which apps were in use, and when. No window titles and no page addresses.
- **Policy:** what the interviewer chose, so the findings are read against it.

It should not contain screenshots, window titles, page addresses or anything else from the candidate's screen.

### What only the interviewer sees

The candidate's app shows the evidence. The interviewer's page shows the same evidence plus help for reading it: how each finding compares with the chosen policy, which questions to ask, and what the finding does not prove.

A numeric likelihood ("72% likely") is not something Sapiens can honestly give. The rules produce three levels, each with its evidence, and there is no data yet from real interviews to turn those into a calibrated percentage. A number would look precise and be invented. The levels, with a plain sentence on what each means, do the job without that risk. If real outcomes are collected later, a likelihood could be built on them.

Because the app is open source and runs on the candidate's computer, nothing computed there can truly be kept from a technical candidate. Anything meant only for the interviewer has to be worked out on the interviewer's page, which is where this help lives.

## How the report reaches the interviewer

The app and the interviewer's page talk directly, computer to computer, using the same technology browsers use for video calls.

- **Finding each other** needs a meeting point for the first few seconds. Free public ones exist and need no account. They see only that two parties are connecting, never the content.
- **The content is encrypted end to end** with the keys in the invitation, so only the interviewer who made the invitation can read it, and the page can tell that the app is the one that was invited.
- **It costs nothing to run.** No server of ours is involved at any point.

What this cannot promise:

- **Some connections will fail.** A direct connection is not possible between every pair of networks, strict corporate networks in particular, and the service that fixes this (a relay) is exactly the part that costs money. Published figures suggest roughly four in five direct connections succeed without one. When it fails, the app says so and writes the report to a file to send by hand.
- **The interviewer has to have the page open** during the session. There is nowhere to leave the report for later.
- **Each side's network address is visible to the other**, as in any direct call.
- **The meeting points are run by other people** and can change or disappear, so the app should know several.

This needs a small trial before it is designed around: which free meeting points to use, and how to do it from a native Mac app.

## The trust problem

A company is asked to believe a report made on the candidate's own computer, by open-source software the candidate could have rebuilt. This is the central weakness of any candidate-side tool, and Sapiens should be honest about it instead of hiding it.

The natural objection is that the candidate installs our build, signed by us, and runs it against an invitation that came from the interviewer. That is the design, and it is what stops the casual cases. It leaves one gap: the signature proves what the candidate downloaded, not what produced the report. The interviewer receives data over a connection, and without something more, cannot tell our app from a modified copy that speaks the same language. The invitation's one-time code stops an old report being reused; it does not stop a new one being made up.

Building a modified copy takes real effort and skill. The people being interviewed for engineering roles are the ones who have it.

What stands between a report and a forgery, from weakest to strongest:

| Measure | Stops | Cost |
|---|---|---|
| The report is tied to the invitation's one-time code | Reusing an old clean report | None |
| The report is signed, and the viewer checks the signature | Editing the file by hand | None |
| The app is signed and notarised by us, and the report says which build made it | Casual tampering | The Apple developer membership |
| **Apple's App Attest**: the report carries proof, checkable by anyone, that a genuine build of Sapiens with our identity made it on real Apple hardware | A rebuilt or modified app pretending to be ours | None beyond the membership. Needs macOS 27 |
| The report arrives live, during the call, over the direct connection | Preparing a report at leisure and sending it afterwards | None |

App Attest is the important one, and it changes what an open-source tool can promise. Anyone can fork Sapiens, but a fork cannot produce an attestation under our app identity. Apple announced App Attest for macOS 27 for ordinary Mac apps; before that it did not work on Macs at all. The attestation can be checked against Apple's published certificate in the report viewer page, with no server. This needs verifying on a release build before it is promised to anyone: developers reported problems during the beta.

What no measure stops, and what the product must say plainly:

- **A second device.** Software on one computer cannot see a phone on the desk.
- **A person who does not run it honestly from the start**, for instance inside a virtual machine. Sapiens reports that it is in one; it cannot see the host.

So the honest promise is: *Sapiens shows what the candidate's computer was doing, says what it could not see, and makes quiet cheating with a hidden desktop assistant much harder.* It is not proof of honesty. A company that needs proof needs an in-person interview.

## Integrations

Sorted by what they cost to build and run.

**Free, and worth doing first**

- **Calendar: just the link.** The invitation link goes in the event description. That works in Google Calendar, Outlook and any tool that makes calendar invites, with nothing to build. The invitation builder can also offer an `.ics` file to download.
- **Knowing the call happened.** Sapiens already sees which apps are in use, so the report can say "Zoom was in use from 10:02 to 10:47" (or Meet in a browser, or Teams) with no integration at all. This gives the report its coverage line and catches a session that was run at the wrong time.
- **Applicant tracking systems: just the file.** Every such system lets an interviewer attach a file or paste a note. The report is a file and a one-paragraph summary.

**Possible later, and not free**

- **A relay** for the direct connection, so that it works on every network.
- **A Zoom app** that shows the session status to everyone in the meeting. Zoom apps are web pages loaded inside the Zoom client, published through Zoom's marketplace with a review, and in practice need a hosted service behind them. It would put the status inside the call itself, where the direct connection puts it on a separate page.
- **Calendar add-ons** for Google and Microsoft that add the invitation with one click. Each needs its marketplace listing and review.
- **Direct connections to applicant tracking systems.** Each is a separate partnership and a hosted service.

Everything in the second group needs a server, which is also where a paid offering naturally begins.

## What costs money, and what does not

| Item | Cost |
|---|---|
| GitHub repository, Pages site, releases, issue tracker | Free |
| Invitation builder and report viewer (static pages) | Free |
| The Apple developer membership | Already needed: the network extension cannot be built or signed without it. It also covers signing, notarisation and App Attest |
| Code signing for Windows, when that port ships | A real cost, later |
| Any hosted service (live status, Zoom app, dashboards) | The first real cost, and the first thing to charge for |

Where revenue can come from, in the order it becomes possible:

1. **Commercial licences** to companies that want to build Sapiens into a closed product (an interview platform, a proctoring suite). The AGPL already makes this the paid route.
2. **A hosted service**: live status during the call, team dashboards, the Zoom and calendar integrations, long-term storage of reports under the company's control.
3. **Support and assurance** for larger companies: a named build they can verify, help with their privacy review.

## Distribution: the part that can sink it

Getting the app onto a candidate's Mac is the highest-friction moment in the whole product.

- **The network extension is a system extension.** macOS makes the user approve it in System Settings with an administrator password, and a company-managed Mac may forbid it. Many candidates will stop here.
- **Shipping it outside the Mac App Store** needs a build signed for direct distribution with a different entitlement from the development one, plus notarisation. Developers have reported macOS refusing to activate such extensions in recent releases even when correctly signed. This needs a real test on a clean Mac before anything else is designed around it.

The product consequence: **Sapiens needs a mode that works without the network extension.** Everything except "which app contacted which host" still works: hidden windows, microphone use, reaction to input, origin of each app. The report already says when the network could not be observed. So there should be two levels, chosen by the company in the invitation:

| Level | Candidate must | Sees |
|---|---|---|
| **Standard** | Install the app, grant Accessibility | Hidden windows, listening, reacting, origins. Not which services were contacted |
| **Full** | Also approve the network extension | Everything |

Standard is what most candidates will accept. It weakens the "uses AI" half of the rules, which leans on the network, so the rules need a look at what they can still conclude at that level.

**Windows matters commercially.** A large share of candidates will be on Windows, and a tool that only half the candidates can run is hard to make policy. The Windows port is at its starting point.

## What to take out of the app, and what to keep

The macOS app grew out of a session recorder, and it used to record things a candidate-side interview tool should not:

- screenshots of every display, and optional screen recording;
- window titles and the addresses of pages in the browser.

None of this was needed for the findings, all of it was far more invasive than the evidence rules, and each item was a reason for a candidate to refuse and for a company's lawyer to object. All of it has been removed from the app entirely, not hidden behind a setting, together with the Screen Recording permission it needed. The permission was later asked for again for one use alone: macOS tells an app without it that every window of every other app hides from screen capture, so it is what makes "hidden from screen capture" true. Nothing on the screen is captured with it. The record it kept beside the report has gone too: the app-level timeline, the counts of input, the log of microphone, camera and audio use, and the log of network connections. The app now writes the report and the invitation the candidate agreed to, and nothing else.

**The timeline stays in the report, at the level of apps.** Which apps were in use and when is useful to the interviewer: it gives the report its coverage line, shows what was happening around a finding, and is something the rules already work out. It names apps and nothing inside them, and the candidate sees it on the report before sending it.

## What the macOS app should become

It was a dashboard of eight sections, with a button that starts and ends a session. As a product it has five moments, and the app is now built around them, as [the interface plan](app-ui-plan.md) describes:

| Moment | Screen | Purpose |
|---|---|---|
| **Invited** | Who is asking, what for, when, what will be observed, the policy | Informed consent |
| **Getting ready** | A short checklist: permissions, displays, anything that will show as a blind spot. A rehearsal that is sent to nobody | No surprises during the interview |
| **In session** | The mark in the menu bar, with a small panel, and one window showing what Sapiens sees now. Nothing is sent while the session runs | Stay out of the way; hide nothing |
| **Finished** | The report, exactly as the interviewer will read it, before the candidate sends it | Nothing said about the candidate that they cannot see |
| **Leaving** | Keep a copy of the report; remove the app | A clean ending |

Principles for the redesign:

- **Calm, never accusatory.** The app is on the candidate's side of the table. Its tone is "here is what was seen", not "you were caught".
- **The words change.** "Clock in", "work session" and "tracked today" belonged to the old product and are gone from the app, which now speaks of starting and ending a session. The words are *invitation*, *session*, *getting ready*, *rehearsal*, *finding*, *not covered* and *report*, and `scripts/check.sh` keeps the old ones out of the app.
- **The brand sets the look:** the warm off-white of the hero image, near-black serif lettering, the orange of the mark used sparingly for emphasis, a lot of space.
- **A finding is always shown with its evidence and with what it does not prove.**
- **Blind spots are as prominent as findings.**

A company-side app is not needed. The interviewer's whole experience is two static pages: one to make the invitation, one to follow the session.

## Fairness and the law

Not legal advice, but the product has to be built so a careful company can use it.

- **Consent must be real.** A candidate who feels they cannot say no has not consented in the sense several privacy laws require. The invitation flow should make the alternative visible, and the company should have one.
- **Collect the minimum.** This was the strongest reason to remove screenshots and titles.
- **The company decides what happens to a report, not us.** With no server we never hold candidate data, which is a real advantage and should be said loudly.
- **No automated decisions.** Sapiens gives evidence to a person. The interviewer guidance should say that a finding is never, alone, a reason to reject someone.
- **Accessibility tools must not be penalised.** Dictation, screen readers and similar tools are exactly the kind of software that listens, reacts to input, and floats above other windows. The scenarios should cover them, and the invitation should let a candidate disclose them in advance.

## What I would build, in order

Notarisation is out of scope until the Apple developer account is sorted out. Without it, a build cannot be handed to a real candidate: macOS blocks an app that is not notarised, and will not load its network extension. So the order puts first everything that can be built and tried on our own machines.

1. **The report.** Decide what is in it, then its format, tied to an invitation.
2. **The invitation and the static pages.** Invitation builder with the three policy choices, landing page, session page.
3. **The direct connection.** A trial first: free meeting points, and how to do it from a native app. Then the real thing, with the file as the fallback.
4. **The five screens**, replacing the dashboard, with the recorder features and their record removed and the app-level timeline kept in the report. Done.
5. **Rehearsal.**
6. **Standard level**: what the rules can conclude without the network extension. This matters more now, since the extension is the part hardest to distribute.
7. **Distribution**, when notarisation is available again: a signed, notarised build on a clean Mac.
8. **App Attest**, once verified on a release of macOS 27.
9. **Windows.**

## Open questions

1. **Levels or a number?** These notes recommend the three levels with help for reading them, and no percentage. Is that acceptable, or is a single score a requirement for buyers?
2. **Failed connections.** Roughly one direct connection in five may fail on strict networks, falling back to a file sent by hand. Is that acceptable for a first version, or is a paid relay worth its cost from the start?
3. **Meeting points run by others.** The direct connection relies on free public services to introduce the two sides. They never see the content. Is depending on them acceptable?
4. **The developer name candidates will see.** macOS shows the signing identity when the app is installed and when the extension is approved. With an individual account that is a person's name. Moving to a company account later changes the app's identity, and every installed copy has to be replaced.
5. **Should these notes be public?** They sit in the repository, which will be public.

## Sources

- [WebRTC connection failures and relays (discussion)](https://groups.google.com/g/discuss-webrtc/c/p0jI379kYHg)
- [WebRTC bugs and where to find them: connection success with and without a relay](https://piranna.github.io/2022/11/30/WebRTC-Bugs-and-Where-to-Find-Them)
- [Zoom: app review process](https://developers.zoom.us/docs/distribute/app-review-process/)
- [Zoom Apps: architecture](https://developers.zoom.us/docs/zoom-apps/architecture/)
- [Apple Developer Forums: App Attest on macOS 27](https://developer.apple.com/forums/thread/831492)
- [Apple Developer Forums: are App Attest or DeviceCheck supported on Macs?](https://developer.apple.com/forums/thread/682488)
- [Apple Developer Forums: DCAppAttestService.isSupported returns false on macOS 27](https://developer.apple.com/forums/thread/836329)
- [Apple Developer Forums: exporting a Developer ID network extension](https://developer.apple.com/forums/thread/737894)
- [Apple Developer Forums: content filter entitlement, legacy versus system extension](https://developer.apple.com/forums/thread/795579)
- [Apple Developer Forums: system extension refused outside /Applications on macOS 26](https://developer.apple.com/forums/thread/820254)
