# Sapiens as a product

Working notes on how Sapiens becomes something a company can use, written before any of it is built. They answer three questions first (what happens when a company gets Sapiens, what happens when it invites a candidate, what happens when the candidate arrives), then cover integrations, the trust problem, what to change in the macOS app, and what is still open.

The constraints these notes are written under:

- **No website and no domain.** A GitHub repository and a GitHub Pages site.
- **No running costs.** No server, no database, no paid service, until there are paying customers.
- **The buyer is a business** that hires and wants to know whether candidates are using hidden AI assistance in interviews.
- **The code is open source** under the AGPL, with a commercial licence for companies that want to embed it.

## The short version

Sapiens can be a complete product with nothing but static pages and the app, because the two sides never need a server between them:

1. The company makes an **invitation** on a static page. The invitation is a link.
2. The candidate opens the link, reads what will be observed, installs the app, and runs it during the interview.
3. The app produces a **report**. The candidate sends it back the same way the invitation came, or shows it live.
4. The company opens the report on another static page, which checks that it is genuine.

Everything is computed on the two people's own computers. GitHub Pages only serves the pages.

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
- As a hiring lead, I want to state our policy in the invitation (AI tools not allowed, or allowed and disclosed), so candidates know the rules before they agree.
- As a hiring lead, I want to know exactly what is collected from candidates, so I can answer legal and candidates' questions truthfully.

**Interviewer**

- As an interviewer, I want to add Sapiens to an interview by pasting one link into the calendar invite, so my process does not change.
- As an interviewer, I want a one-page result I can read in a minute after the call, so I know whether there is anything to follow up on.
- As an interviewer, I want the result to tell me what it could not see, so I do not mistake "nothing found" for "nothing there".
- As an interviewer, I want guidance on what to do with a finding, so I ask a question instead of making an accusation.

**Candidate**

- As a candidate, I want to see who is asking, what will be observed and for how long before I install anything, so I can decide.
- As a candidate, I want to see my own report before anyone else does, so nothing is said about me that I have not seen.
- As a candidate, I want the observation to stop when the interview ends, and to remove the app completely afterwards.
- As a candidate who uses a password manager, a dictation tool or an editor with a coding assistant, I want to know these will not get me accused.
- As a candidate who is not comfortable installing it, I want to be told what the alternative is.

## Flow 1: a company gets Sapiens

There is nothing to buy and nothing to sign up for. "Getting" Sapiens means reading the page and making a first invitation.

```mermaid
flowchart TD
    A[Hiring lead lands on the GitHub Pages site] --> B[Reads: what it observes, what it cannot see, what a finding means]
    B --> C[Opens the invitation builder, a static page]
    C --> D[Enters company name, interview title, date and length, policy on AI tools]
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
    A[Candidate opens the link] --> B[Landing page shows: who is asking, when, what is observed, what is not, the policy]
    B --> C{Willing?}
    C -->|No| D[Page shows how to tell the company and ask for the alternative]
    C -->|Yes| E[Downloads Sapiens and opens the invitation in it]
    E --> F[App repeats the request and asks for consent]
    F --> G[Pre-flight: permissions, displays, virtual machine, what cannot be seen]
    G --> H[Candidate starts the session, or it starts at the scheduled time]
    H --> I[During the interview: a quiet status in the menu bar; the candidate can open their own evidence at any time]
    I --> J[Session ends at the scheduled time or when the candidate ends it]
    J --> K[Candidate reads the report]
    K --> L{Send it?}
    L -->|Yes| M[App writes the report file; candidate sends it or uploads it where the company asked]
    L -->|No| N[Nothing leaves the computer. The company learns only that no report came]
    M --> O[App offers to remove itself and its data]
```

Design rules for this flow:

- **Consent is asked twice**, once on the page before download and once in the app before the session, because the first is easy to click through.
- **Pre-flight happens before the interview, not during it.** A candidate should find out about a missing permission the day before, not while the interviewer waits. The invitation link should work days ahead for a rehearsal.
- **The candidate sees the report first and chooses to send it.** This is the single strongest answer to "is this spyware?".
- **Nothing is hidden from the candidate.** The live evidence screen stays available throughout.
- **Leaving is clean.** One action removes the app, its extension and its data.

## Flow 4: the company reads the result

```mermaid
flowchart TD
    A[Interviewer receives the report file] --> B[Opens the report viewer, a static page, and drops the file in]
    B --> C[The page checks, in the browser: is it for this invitation? is it unaltered? did a genuine Sapiens build make it?]
    C --> D[Summary: findings, what could not be seen, the time covered]
    D --> E{Anything to follow up?}
    E -->|No| F[Done]
    E -->|Yes| G[Evidence for each finding, in plain words, with what it does and does not show]
    G --> H[Guidance: ask the candidate about it. A finding is a reason for a question]
```

The report should fit on one screen:

- **Coverage:** the session ran from 10:02 to 10:47; a call app was in use for 44 of those minutes.
- **Blind spots:** a second display was connected; the network could not be observed.
- **Findings:** none, or each one with its evidence.
- **Policy:** what the company said was allowed, so the findings are read against it.

It should not contain screenshots, window titles, page addresses or anything else from the candidate's screen. See "What to take out of the app".

## The trust problem

A company is asked to believe a report made on the candidate's own computer, by open-source software the candidate could have rebuilt. This is the central weakness of any candidate-side tool, and Sapiens should be honest about it instead of hiding it.

What stands between a report and a forgery, from weakest to strongest:

| Measure | Stops | Cost |
|---|---|---|
| The report is tied to the invitation's one-time code | Reusing an old clean report | None |
| The report is signed, and the viewer checks the signature | Editing the file by hand | None |
| The app is signed and notarised by us, and the report says which build made it | Casual tampering | The Apple developer membership |
| **Apple's App Attest**: the report carries proof, checkable by anyone, that a genuine build of Sapiens with our identity made it on real Apple hardware | A rebuilt or modified app pretending to be ours | None beyond the membership. Needs macOS 27 |
| The interviewer watches a live status during the call | Swapping in a prepared report afterwards | Needs a way to show it live |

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

- **A Zoom app** that shows the session status to everyone in the meeting. Zoom apps are web pages loaded inside the Zoom client, published through Zoom's marketplace with a review, and in practice need a hosted service behind them. This is the natural "live status" channel, and the first thing I would build once there is revenue to pay for hosting.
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

## What to take out of the app

The macOS app grew out of a session recorder and still records things a candidate-side interview tool should not:

- screenshots of every display, and optional screen recording;
- window titles and the addresses of pages in the browser;
- a timeline of everything used.

None of this is needed for the findings, all of it is far more invasive than the evidence rules, and each item is a reason for a candidate to refuse and for a company's lawyer to object. My recommendation is to remove them from the product entirely, not hide them behind a setting. What remains is the part that reads counts and facts and never contents, which is also the part the privacy page can defend line by line.

This also removes most of the code the review found to be outside the architecture.

## What the macOS app should become

Today it is a nine-tab dashboard built around "clock in" and "clock out". As a product it has five moments, and each is one screen:

| Moment | Screen | Purpose |
|---|---|---|
| **Invited** | Who is asking, what for, when, what will be observed, the policy | Informed consent |
| **Getting ready** | A short checklist: permissions, displays, anything that will show as a blind spot | No surprises during the interview |
| **In session** | A small menu bar status. One window, opened on demand, showing the candidate their own evidence | Stay out of the way; hide nothing |
| **Finished** | The report, exactly as the company will see it | The candidate sees it first |
| **Sent, or not** | Save or send the report; remove the app | A clean ending |

Principles for the redesign:

- **Calm, never accusatory.** The app is on the candidate's side of the table. Its tone is "here is what was seen", not "you were caught".
- **The words change.** "Clock in", "work session" and "tracked today" belong to the old product. The words are *invitation*, *session*, *evidence*, *report*.
- **The brand sets the look:** the warm off-white of the hero image, near-black serif lettering, the orange of the mark used sparingly for emphasis, a lot of space.
- **A finding is always shown with its evidence and with what it does not prove.**
- **Blind spots are as prominent as findings.**

A company-side app is not needed. The interviewer's whole experience is two static pages.

## Fairness and the law

Not legal advice, but the product has to be built so a careful company can use it.

- **Consent must be real.** A candidate who feels they cannot say no has not consented in the sense several privacy laws require. The invitation flow should make the alternative visible, and the company should have one.
- **Collect the minimum.** This is the strongest reason to remove screenshots and titles.
- **The company decides what happens to a report, not us.** With no server we never hold candidate data, which is a real advantage and should be said loudly.
- **No automated decisions.** Sapiens gives evidence to a person. The interviewer guidance should say that a finding is never, alone, a reason to reject someone.
- **Accessibility tools must not be penalised.** Dictation, screen readers and similar tools are exactly the kind of software that listens, reacts to input, and floats above other windows. The scenarios should cover them, and the invitation should let a candidate disclose them in advance.

## What I would build, in order

1. **Prove distribution.** A signed, notarised build installed on a clean Mac, with and without the network extension. If this does not work, the rest changes.
2. **The report.** Decide what is in it, then the file format, signed and tied to an invitation.
3. **The invitation and the two static pages.** Invitation builder, landing page, report viewer.
4. **The five screens**, replacing the dashboard, with the recorder features removed.
5. **App Attest**, once verified on a release of macOS 27.
6. **Standard level**: what the rules can conclude without the network.
7. **Windows.**

## Open questions

1. **Policy default.** Should the invitation default to "AI tools are not allowed" or "allowed if disclosed"? It changes which findings appear at all.
2. **Who holds the report?** As designed, the candidate sends it. Is that acceptable to buyers, or will they insist on receiving it without the candidate in the middle? The second needs a server.
3. **Live or after?** Is a report after the call enough for a first version, or is a live status during the call essential? Live needs a server or a Zoom app.
4. **Rehearsal.** Should a candidate be able to run a practice session alone and see what a report would say? I think yes: it removes most of the fear.
5. **The name on the build.** App Attest and notarisation tie the product to one Apple developer identity. It should be the company's, not an individual's, before the first real candidate runs it.
6. **How much to say about limits.** I have assumed full candour about second devices and virtual machines. A buyer may prefer less. I would keep the candour: a tool caught overstating itself in this market does not recover.

## Sources

- [Zoom: app review process](https://developers.zoom.us/docs/distribute/app-review-process/)
- [Zoom Apps: architecture](https://developers.zoom.us/docs/zoom-apps/architecture/)
- [Apple Developer Forums: App Attest on macOS 27](https://developer.apple.com/forums/thread/831492)
- [Apple Developer Forums: are App Attest or DeviceCheck supported on Macs?](https://developer.apple.com/forums/thread/682488)
- [Apple Developer Forums: DCAppAttestService.isSupported returns false on macOS 27](https://developer.apple.com/forums/thread/836329)
- [Apple Developer Forums: exporting a Developer ID network extension](https://developer.apple.com/forums/thread/737894)
- [Apple Developer Forums: content filter entitlement, legacy versus system extension](https://developer.apple.com/forums/thread/795579)
- [Apple Developer Forums: system extension refused outside /Applications on macOS 26](https://developer.apple.com/forums/thread/820254)
