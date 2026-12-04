# Formats

Two things travel between a company and a candidate: an invitation going out and a report coming back. This page is the contract for both. The app, the core and the web pages all follow it, and each refuses anything that does not.

Both are JSON, with camelCase field names. Both carry a `version`: an invitation is version 1, and a report is [version 1, 2 or 3](#the-three-versions). A reader refuses a version it does not know and any field it does not know, so a mistake is an error and never a silent default.

The invitation travels as it is, inside a link. The report of a session travels [sealed](#the-sealed-report) to a key the invitation carries, so that only the interviewer can open it and nobody can change it on the way. Nothing signs the invitation, so the interviewer's browser keeps [a digest of it](#the-report-key-and-the-reading-key) and refuses a report whose session ran under an invitation that differs from the one that was made.

## The invitation

An invitation says who is asking, for what, when, and under which rules. The interviewer makes it in the browser. Nothing of it is sent anywhere. The browser keeps [the reading key](#the-report-key-and-the-reading-key) that opens its report and, to fill the form the next time, the interviewer's own answers; [The site](site.md#what-the-browser-keeps) says exactly what.

```json
{
  "version": 1,
  "id": "q3J8m0Yw2bq1sVfXkT9cUA",
  "company": "Northwind",
  "logo": null,
  "interviewer": "Dana Okafor",
  "interviewerEmail": "dana.okafor@northwind.example",
  "title": "Senior engineer interview",
  "startsAt": "2026-12-04T10:00:00Z",
  "minutes": 45,
  "policy": "notAllowed",
  "level": "standard",
  "reportKey": "BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q"
}
```

| Field | Meaning |
|---|---|
| `version` | `1`. |
| `id` | 16 random bytes, base64url without padding. Ties a report to this invitation. |
| `company`, `interviewer`, `title` | Shown to the candidate. Each 1 to 120 characters. |
| `interviewerEmail` | Where the report goes: the app addresses its mail draft to it. [Its own section](#the-interviewers-email) says what it may hold. |
| `logo` | The company's logo, or `null` when the interviewer added none. Shown beside the company's name. [Its own section](#the-logo) says what it may hold. |
| `startsAt` | When the interview starts, as UTC in ISO 8601 with a `Z`. |
| `minutes` | How long the session may run. 5 to 480. |
| `policy` | Whether the candidate may use AI tools: `notAllowed`, `allowedIfDisclosed` or `allowed`. There is no default; the interviewer chooses. |
| `level` | How much Sapiens is asked to see: `standard` (no network observer) or `full`. |
| `reportKey` | The public key the report of a session under this invitation is sealed to. [Its own section](#the-report-key-and-the-reading-key) says how it is written and where its other half is kept. |

Every field is required, and none has a default.

### The interviewer's email

The app opens a mail draft addressed to `interviewerEmail` when the candidate sends the report, so every reader holds it to a plain rule and refuses an address that breaks it:

- at most 254 characters, with exactly one `@`;
- before the `@`, a name of one or more letters `A` to `Z` and `a` to `z`, digits, and the marks ``. ! # $ % & ' * + / = ? ^ _ ` { | } ~ -``, which are the characters a browser's own email field accepts;
- after the `@`, a domain of two or more labels joined by dots, each label 1 to 63 letters `A` to `Z` and `a` to `z`, digits and hyphens, and neither starting nor ending with a hyphen.

So an address holds no space, no comma, no angle bracket, no line break and no character outside ASCII: nothing that could add a second recipient or a header to the draft. The rule is narrower than the standards for mail, which allow quoted names and addresses outside ASCII; an interviewer with such an address gives another one. Whoever writes the address into a `mailto:` link still percent-encodes it, because `%`, `&`, `?`, `+` and `=` are allowed in a name. The invitation page trims spaces around what the interviewer typed and changes nothing else.

### The report key and the reading key

When the interviewer makes an invitation, the browser makes a key pair for it on the curve P-256, with Web Crypto (`generateKey` for `ECDH` on `P-256`). One pair belongs to one invitation.

| Half | Name | Written as | Where it is |
|---|---|---|---|
| Public | The report key, `reportKey` | The point, uncompressed: the byte `04`, then X and Y, 32 bytes each, big-endian. These 65 bytes as base64url without padding, 87 characters. It is what Web Crypto exports as `raw` and what CryptoKit calls the `x963Representation`. | In the invitation, so in the link the candidate receives. |
| Private | The reading key | The scalar, 32 bytes, big-endian, as base64url without padding, 43 characters. It is the `d` of the key exported as a JWK, and what CryptoKit calls the `rawRepresentation`. | In the interviewer's browser only. It is in no link that is sent to anyone and in no file the app writes. |

Every reader of an invitation checks that `reportKey` is base64url without padding, decodes to 65 bytes and starts with the byte `04`, and refuses it otherwise. That is all the core can check, because it holds no cryptography. Whether the 65 bytes are a point on the curve is checked by whoever uses the key: the app has CryptoKit read it when the invitation arrives, and refuses the invitation as `invalid` when CryptoKit does not accept it, and the Windows host has `p256` read it when it reads the link, before it asks the candidate to agree, and refuses the invitation in the words of a link it could not read. Either way a session never ends with a report that cannot be sealed.

A browser cannot use a private scalar without its public point, so wherever the reading key is kept or carried, the invitation's id and the report key are beside it. A fourth part is kept with them: **the invitation's digest**, which is how a reader knows that the invitation inside a report is the one the interviewer made. The four together are **the kept key**, written as one line of text:

```
<invitation id>.<reading key>.<report key>.<invitation digest>
```

The invitation's digest is the SHA-256 (Web Crypto `digest`) of the invitation written as JSON in UTF-8, with its twelve fields in the order of the table above and nothing between them, which is exactly what `JSON.stringify` writes for the invitation the page made and what [the link](#as-a-link) carries before base64url. The 32 bytes are written as base64url without padding, 43 characters. The invitation is not secret and nothing signs it, so anyone who has the link can change its policy, its level, its times or its key and hand the result to the app, which cannot tell. The digest is what catches that: it stays with the interviewer, and a report is shown only when the invitation inside it, written the same way, has the same digest ([Opening](#opening)).

For the invitation above, whose report key belongs to the key pair of [the shared cases](#the-shared-cases), the kept key is `q3J8m0Yw2bq1sVfXkT9cUA.AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA.BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q.uYt5qc8z5okywx8jeuAY0f9uGDsAgwk3J93tpgxzwrY`: 22, 43, 87 and 43 characters, joined by three dots. A reader of a kept key refuses one that is not four parts of exactly those forms.

The kept key is in two places, and nowhere else:

| Place | Form |
|---|---|
| The browser's local storage, on the site's own origin | One entry for each invitation made in this browser: its name is `sapiens.readingKey.<invitation id>` and its value is the kept key. It is written when the invitation is made and read by the report page. It is never sent: the pages make no request that could carry it. |
| The reading key the invitation page offers as a backup | The kept key as text: copied, or saved as a small text file, `<title>, Sapiens reading key.txt`, which says what it is and holds the kept key on a line of its own. The report page takes it from that file, dropped or chosen, or pasted into a field, and finds it in any text that holds exactly one kept key. |

The kept key is never written into an address. A link that carried it would stay in the browser's history after the page had read it, would be offered again by the address bar, and would be uploaded by a browser that syncs its history; and a page that takes a key from its address can be handed one by anybody who sends a link. So the report page reads nothing of a key from its address, and a key reaches it only by what the interviewer does on the page.

Whoever holds the kept key can read the report, so it is for the interviewer to keep and never to send. Losing both the browser's entry and the saved copy means the report of that invitation cannot be opened by anyone; the candidate would have to be invited again.

### The logo

The logo travels inside the invitation, because there is no server to keep it. It is a `data:` URL written exactly as `data:image/png;base64,…` or `data:image/webp;base64,…`, and every reader refuses one that:

- names a media type other than `image/png` or `image/webp`, or writes it any other way (with parameters, or in capitals);
- is not standard base64 with its padding, or holds a space or a line break;
- holds more than 768 bytes of image, counted after decoding;
- does not start with the signature of the image type it names (the eight bytes of a PNG, or `RIFF` and `WEBP` for a WebP).

The readers check no more of the image than its signature, and decode none of it. Whoever shows the logo shows it in a square, scaled to fit and never stretched.

The invitation page makes the logo from an image file the interviewer chooses: it crops it to a square in the browser and scales it down to 56 by 56 pixels, twice the 28 points it is shown at, for a sharp screen. It does not rely on the browser to write the image, because the browser's own PNG keeps every colour and is too large, and Safari does not write WebP at all. Instead the page reduces the image to at most 16 colours, keeping transparent parts transparent, and writes it itself as a PNG with a palette. When that is over 768 bytes, it tries 48, 40 and 32 pixels with 16 colours, and then 8 and 4 colours at each size; a logo keeps its colours before it keeps its sharpness, because a logo with the wrong colours looks wrong at any size. Where the browser does write WebP, it also tries a WebP at each size and keeps it only when it is the smaller of the two. A simple logo fits at 56 pixels, a detailed one or a photograph at 48 or 40, and 16 colours at 32 pixels always fit. An SVG without its own width and height is drawn at 512 pixels on its longest side, in the shape of its viewBox, before it is made small.

### As a link

The invitation travels as a link. The payload is the JSON above, encoded as UTF-8 and then base64url without padding.

| Form | Used for |
|---|---|
| `https://<site>/join/#<payload>` | What the interviewer sends. The part after `#` is never sent to a server. |
| `sapiens://invite/<payload>` | What the join page opens, to hand the invitation to the app. |

The payload of the invitation above is 510 characters, of which the report key and the email address take about 200. A logo adds to it: one at the limit of 768 bytes makes the payload 1,902 characters, so the link a candidate receives is about 1,950 characters with the address of the site in front (1,942 at `https://example.github.io/sapiens/join/`). The limit is set so that a link with a logo stays under the 2,000 or so characters that mail apps carry, for an email address of the example's length; a longer address adds four characters to the link for every three of its own. The mail draft the invitation page opens holds the suggested wording and the link, so it is about 2,300 characters without a logo and about 3,700 with one at the limit; some mail apps cut a `mailto:` draft at about 2,000 characters, and an interviewer whose draft arrives without the end of the link copies the link instead.

A link that cannot be opened is refused for one of four reasons, which the join page and the app both use, each with the problems found:

| Reason | When |
|---|---|
| `missing` | The link carries no invitation: it is neither form above, or nothing follows the `#` or `invite/`. |
| `unreadable` | The payload is not base64url without padding, not UTF-8, or not JSON. |
| `unknownVersion` | The JSON is an object whose `version` is not one this reader knows. |
| `invalid` | Anything else this page says an invitation must be. |

`core/fixtures/formats/invitation-cases.json` gives the reason for every refused case, and the core, the site and the app are each tested against it. `core/fixtures/formats/invitation-links.json` holds the two forms of the link to `invitation.json` as the site writes them, and the core reads the invitation back from both.

## What the policy means for a finding

The rules produce the same findings whatever the policy. The policy decides whether a finding is within what the interviewer allowed.

| Finding | `notAllowed` | `allowedIfDisclosed` | `allowed` |
|---|---|---|---|
| Uses AI services | outside | within, shown for comparison with what the candidate disclosed | within |
| Worth a closer look | outside | outside | outside |
| Likely hidden AI assistant | outside | outside | outside |

A tool kept out of sight is never within policy.

## The report

A report is what a session produced. The core assembles it and writes it; the app adds nothing to the bytes the core wrote and removes nothing from them. The report of a session is [sealed](#the-sealed-report) around those bytes before it is saved; the report of a rehearsal is saved as they are, and the core leaves every finding out of it. It holds no screenshots, no window titles, no web addresses and nothing a person typed or said.

```json
{
  "version": 3,
  "invitation": { "version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "logo": null, "interviewer": "Dana Okafor", "interviewerEmail": "dana.okafor@northwind.example", "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45, "policy": "notAllowed", "level": "standard", "reportKey": "BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q" },
  "session": {
    "startedAt": "2026-12-04T10:02:11Z",
    "endedAt": "2026-12-04T10:45:00Z",
    "endedBy": "schedule",
    "isRehearsal": false,
    "secondsCovered": 2569
  },
  "writtenBy": { "version": "0.1", "build": "1" },
  "notCovered": [
    { "what": "A second display", "detail": "Connected. What it shows cannot be known." }
  ],
  "apps": [
    {
      "name": "Helper",
      "icon": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==",
      "usageAtTheEnd": "background",
      "usageAtTheEndLabel": "Background activity",
      "secondsByUsage": [ { "usage": "background", "label": "Background activity", "seconds": 1860 } ],
      "microphoneSeconds": 1802,
      "finding": {
        "level": "hiddenAssistant",
        "label": "Likely hidden AI assistant",
        "isWithinPolicy": false,
        "evidence": [
          { "seen": "Contacted listed AI services", "measure": null, "services": ["OpenAI", "Deepgram"] },
          { "seen": "Had windows that screen capture cannot see", "measure": "28m 10s", "services": [] },
          { "seen": "Not signed by any developer", "measure": null, "services": [] }
        ]
      }
    }
  ],
  "cameraAndMicrophone": {
    "cameras": [
      { "seen": "The built-in camera was on", "measure": "30m 58s", "note": null }
    ],
    "soundInputs": [
      {
        "app": "Meeting",
        "lines": [
          { "seen": "Took its sound from a software microphone, made by Existential Audio Inc.", "measure": "42m 40s", "note": "A software microphone is a program that acts as a microphone and can carry any sound. Noise removal, mixers and recording tools are software microphones too. This does not show that the voice was changed." }
        ]
      }
    ],
    "programsByName": [],
    "finding": { "level": "softwareDeviceUse", "label": "Software device in use", "softwareDevices": "microphone" }
  },
  "partsOfTheOperatingSystemLeftOut": 14,
  "timeline": [
    { "app": "Meeting", "fromSecond": 0, "toSecond": 131 },
    { "app": "Editor", "fromSecond": 131, "toSecond": 2569 }
  ]
}
```

| Field | Meaning |
|---|---|
| `version` | `3`, which is what the core writes. Versions `1` and `2` are read as well: [their own section](#the-three-versions) says how the three differ. |
| `invitation` | The invitation this session ran under, exactly as received. Required unless the session is a rehearsal: only a rehearsal run with no invitation has `null` here. |
| `session.endedBy` | `schedule` when the time ran out, `candidate` when the candidate ended it. |
| `session.isRehearsal` | A rehearsal is never sent to anyone and never sealed, and its report carries no finding: the core writes `null` for the `finding` and the `icon` of every app, whatever the rules found while it ran. A rehearsal is a file the candidate can read, and one that listed findings would show a candidate what a session reports before they sit it. A report viewer shows it only as a rehearsal. |
| `session.secondsCovered` | How many seconds were observed. When the rules were restarted after an error, only the seconds after the last restart: what was seen before then is not in the report, and `notCovered` says so in a line whose `what` is "The evidence rules". |
| `writtenBy` | Which Sapiens wrote the report, as that Sapiens states it: the `version` of the host that ran the session and the `build` that tells two builds of that version apart. [Its own section](#which-sapiens-wrote-it) says what it may hold and what it does not show. |
| `notCovered` | What could not be seen. `what` names it in a few words; `detail` is one sentence. Empty when everything was in view. A session at the `standard` level, and a rehearsal with no invitation, which runs at that level, does not observe the network: its `Network connections` line says `Not observed at the Standard level.`, a fact of the level rather than a loss. |
| `apps` | Every app seen, most actively used first, except the parts of the operating system counted in `partsOfTheOperatingSystemLeftOut`. |
| `apps[].icon` | The app's own icon, or `null`. Only an app with a finding carries one, and only when the host could read it: a program outside any app bundle, such as a command-line tool or a helper run on its own, has none, and the report never puts another image in its place. [Its own section](#the-icon) says what it may hold. |
| `apps[].secondsByUsage` | The app's use over the whole session: the seconds it spent in each kind of use, `activeUse`, `passiveUse`, `background` or `idle`, most active kind first. A kind it spent no second in is left out. `label` is the kind in words. |
| `apps[].usageAtTheEnd` | The kind of use the app was in during the last second observed. It says how the app stood when the session ended and nothing about the time before: an app in active use for most of a session and quiet in its last minutes is `idle` here. An app that had been quiet long enough to be forgotten is `idle`. |
| `apps[].usageAtTheEndLabel` | `usageAtTheEnd` in words. |
| `apps[].microphoneSeconds` | Seconds the app used the microphone. `0` when it never did. |
| `apps[].finding` | `null`, or the AI finding. |
| `finding.level` | `aiUse`, `suspected` or `hiddenAssistant`. |
| `finding.isWithinPolicy` | Whether the invitation's policy allows this, by the table above. A report that places a finding differently from the table is refused. |
| `finding.evidence` | What was seen, one line each. `seen` is the fact, in the past tense. `measure` is how much of it (a duration, a count, a list of program names) or `null`. `services` names the listed AI services the line is about, in the order they were first contacted, and is empty for every other line. A line has a measure or names services, never both: the services are its measure. |
| `services[]` | A name from [the core's list of AI services](../core/fixtures/formats/listed-ai-services.json), exactly as written there. A reader shows each by the service's mark in place of its name, or by a plain mark of its first letter when it has none, and keeps the name as what a screen reader says and what a pointer resting on the mark shows; [Service marks](../site/assets/service-marks/NOTICE.md) says which services have one and where each came from. |
| `cameraAndMicrophone` | Which camera and microphone devices were in use on the computer during the session, as facts, and the level those facts reach together. It never raises, changes or removes the finding of an app. [Its own section](#camera-and-microphone) says what it holds. Version `1` does not have it, and version `2` has it without its `finding`. |
| `partsOfTheOperatingSystemLeftOut` | How many apps were left out of `apps` because the host said they are parts of the operating system, they were never in active or passive use, and they did nothing that bears on an AI finding. A whole number from 0 to 4294967295. [How it works](how-it-works.md#the-session-and-its-report) has the rule. |
| `timeline` | Which app had focus, and when, in seconds from the start of the session. Names apps and nothing inside them. Stretches with no app in focus are left out, and so are the time before the rules were last restarted and the time nothing was observed, both of which still count, so the stretches after them keep their place and none is joined across them. The last `toSecond` can therefore be more than `secondsCovered`. Every stretch has a length: its `toSecond` is greater than its `fromSecond`. |

### The three versions

A report is version `1`, `2` or `3`, and every reader reads all three.

| Version | Holds |
|---|---|
| `1` | Everything on this page except `cameraAndMicrophone`. A version 1 report that has the field is refused, as any unknown field is. |
| `2` | The same, and `cameraAndMicrophone` without its `finding`. The part is required: a version 2 report without it, or with `null` there, is refused, and so is one whose part has a `finding`, even `null`. |
| `3` | The same, and `cameraAndMicrophone.finding`, which is required and may be `null`. A version 3 report whose part leaves it out is refused. |

Nothing else differs. A version 3 report with `cameraAndMicrophone.finding` taken out and its `version` set to `2` is a version 2 report, and `core/fixtures/formats/report-version-2.json` is the example above written that way. A version 2 report with its `cameraAndMicrophone` taken out and its `version` set to `1` is a version 1 report, and `core/fixtures/formats/report-version-1.json` is that one written that way. The core writes version 3 only. Versions 1 and 2 are still read because apps released before the camera and microphone part, and before its level, write them, and their reports must keep opening exactly as they did. A reader shows a version 1 report with no camera and microphone part at all: it does not say that no device was seen, because that version never looked. It shows a version 2 report's part with no level and no question, and does not say that the part has none, because that version never weighed one.

Any other version is refused.

### Camera and microphone

`cameraAndMicrophone` says which camera and microphone devices were in use on the computer while the session ran, whether a program provides them, and for how long. It is read from what each device declares about itself and from who provides it. No picture and no sound is read, and neither the camera nor the microphone is opened.

A device is stated once it was in use for [the time the numbers give](how-it-works.md#the-numbers-in-one-place), and "long enough" below means that long.

The lines are facts. A camera or a sound input provided by a program is what noise removal, a mixer, a presenter tool, a background tool and a phone used as a webcam all leave, so each line says beside it what else reads the same, and no line raises, changes or removes the finding of an app. The part's own `finding` weighs the lines together, on a ladder of its own, as an app's finding weighs that app's evidence. [Limitations](limitations.md#camera-and-microphone-devices) says what the part does not show.

| Field | Meaning |
|---|---|
| `cameras` | One line for each kind of camera that was in use long enough, cameras a program provides first. One more line follows when the built-in camera and a camera a program provides were in use in the same seconds, which says that this fits both readings. When no camera was in use in any second, every second of the session could be read, and a camera was listed in at least one, it holds one line that says so. It is empty when cameras could not be read, and when none was ever listed: `notCovered` then has one line whose `what` is "Cameras", which says that cameras could not be read when they could not be in some second, and otherwise that no camera was found. A camera whose use the host could not read is on no line, and `notCovered` has a line whose `what` is "Whether a software camera was on", or "Whether a camera was on" for any other camera. A camera in use whose provider or declared kind could not be read is on no line either, and `notCovered` has "A camera that was on". |
| `soundInputs` | One entry for each app that had a sound input stated, in the order of the apps' names. `app` is the app's name, as in `apps`; `lines` are the sound inputs it had long enough. An input whose kind could not be read is a line that says so, and `notCovered` has a line whose `what` is "A microphone of an app"; an app that used the microphone while the host listed no sound input for it has that line too. A device that was among the app's sound outputs too, beside another input, is not stated as a sound input: its line says that it was among the devices of both. When the host could not read sound inputs at all, no app has an entry, and `notCovered` says so. |
| `programsByName` | One entry for each app that used the microphone long enough under the name of a program made to change a face or a voice, in the order of the apps' names, with one line that says so. It is a match by name and nothing else, so it is kept apart from `soundInputs`, and it is stated whether or not the host could read sound inputs. |
| `finding` | `null`, or the level the lines reach together, by [the ladder below](#the-level-of-the-camera-and-microphone-part). Version `2` does not have it. |
| `finding.level` | `softwareDeviceUse`, `suspected` or `alteredCameraOrVoice`. |
| `finding.label` | The level in words: "Software device in use", "Worth a closer look" or "Likely altered camera or voice". |
| `finding.softwareDevices` | Which kinds of software device the lines state: `camera`, `microphone` or `cameraAndMicrophone`. |
| `seen` | The fact, in the past tense. It is written in plain words ("A software camera was on, made by OBS Project"). A kind a device only reports about itself ("An external camera was on") has a note that says so. |
| `measure` | How long it lasted, or `null`. |
| `note` | What else reads the same, or what the line does not show, in one sentence; `null` when the line needs none. A reader shows it directly under the line. |

No device is named, because the name of a device can hold a person's name and no host reads it. A device a program provides is written as made by the maker of what provides it ("made by OBS Project"), or by its identifier when no maker was read; when what provides it could not be read, the line says that its maker could not be read. A device no program provides is written by its kind alone.

The report of a rehearsal has every list empty and `finding` `null`, whatever was in use, and its `notCovered` leaves out the lines that come from these lists, such as "A camera that was on": a rehearsal is a file the candidate can read.

#### The level of the camera and microphone part

Only what the lines state counts, so a device counts once it is stated, as a line does.

| Stated | `level` |
|---|---|
| Only built-in or hardware devices, or nothing | none: `finding` is `null` |
| One kind of software device: a software camera, or a software microphone, also one an app had beside another microphone | `softwareDeviceUse` |
| A software camera and a software microphone in the same session, or a software camera on at the same time as the built-in one | `suspected` |
| Either of those, and an app under `programsByName` | `alteredCameraOrVoice` |

A device whose kind, provider or use could not be read never raises the level: it is on no line, or on a line that says it could not be identified, and `notCovered` says so. A device listed only as both a microphone and a speaker never raises it either, because it may only be where the app played its sound. An app under `programsByName` with no software device stated gives no level, because the match is by name only.

The question to ask is not in the report: a reader writes it from the level, as it writes the one under an app's finding from the app's name. It shows it with the level, under "Only you see this", and the candidate never sees either.

| `level` | The question |
|---|---|
| `softwareDeviceUse` | "Ask what the software camera is and what it was for." when `softwareDevices` is `camera`, "Ask what the software microphone is and what it was for." when it is `microphone`, and "Ask what the software camera or microphone is and what it was for." otherwise. |
| `suspected` and `alteredCameraOrVoice` | "Ask them to switch to the built-in camera and microphone, and see whether the picture and the voice stay the same." |

### Which Sapiens wrote it

The host tells the core its version and its build when it concludes the session, in the `writtenBy` of [the conclude request](architecture.md#two-ways-in), and the core writes them into the report as they were said.

- `version` is the version of the host that ran the session, as its maker numbers releases: `0.1.0`.
- `build` is a build identifier: text that tells two builds of the same `version` of the same host apart, and means nothing else. It is not the name of an operating system and not a second version. Two reports with the same `version` and `build` were written by the same build, if both statements are true.

Neither field says which operating system the host ran on, and the report has no field that does.

| Host | `version` | `build` |
|---|---|---|
| The macOS app | Its `CFBundleShortVersionString` | Its `CFBundleVersion`, a number that grows with each build |
| The Windows host | The version of its crate (`CARGO_PKG_VERSION`) | What `SAPIENS_BUILD` held in the environment when it was compiled |

A host says `unknown` for one it was not given: the macOS app when its bundle does not state it, the Windows host when it was compiled without `SAPIENS_BUILD`. Each is 1 to 40 characters, of letters `A` to `Z` and `a` to `z`, digits, and the marks `.`, `-`, `_` and `+`; every reader refuses anything else, so the statement cannot carry a sentence.

It is a statement and not proof. A report reader shows it as what the app said about itself, and never as a confirmation: an app rebuilt from the source can say any version and build, and the seal does not show which app made a report ([Limitations](limitations.md#what-the-seal-shows-and-what-it-does-not)).

### The icon

The icon travels inside the report, because the interviewer's browser cannot see the candidate's Mac. It is a `data:` URL written exactly as `data:image/png;base64,…`, and every reader refuses one that:

- names any media type other than `image/png`, or writes it any other way (a WebP, which a logo may be, is not an icon);
- is not standard base64 with its padding, or holds a space or a line break;
- holds more than 8,192 bytes of image, counted after decoding;
- does not start with the eight bytes of a PNG.

These are the logo's checks with one media type and a larger limit, and the readers check no more of the image than its signature. The icon in the example above is a PNG of one pixel, to keep the example short.

The macOS app reads the icon of the app bundle a program belongs to, only for apps whose origin the core asks about, and keeps it for each bundle. It draws it at 64 by 64 pixels, twice the 32 points it is shown at, and writes it as a PNG with every colour. When that is over 8,192 bytes it draws it at 56, 48, 40 and then 32 pixels, keeping the first that fits; 32 pixels always fit. The icons of the apps on one Mac came to 3 to 8 KB at 64 pixels, so nearly every one keeps its full size. The core copies the icon into the report only for an app with a finding, so a report carries a few icons at most. Whoever shows the icon shows it in a rounded square, scaled to fit and never stretched, and shows a plain mark of the app's first letter in the same square when there is none.

### As a file

The app saves one file for each session, and the end of its name says what it holds.

| Session | File | Holds |
|---|---|---|
| Under an invitation | `<title> <date>.sapiens` | [The sealed report](#the-sealed-report), which is not text and which the candidate cannot read. |
| A rehearsal, with an invitation or with none | `<title> <date>.sapiens.json` | The JSON above, byte for byte as the core wrote it, which for a rehearsal holds no finding. A rehearsal is never sent, so it is not sealed, and one with no invitation has no key to be sealed to. |

- `<title>` is the invitation's `title`. A rehearsal with no invitation is titled `Rehearsal`. A character a file name cannot hold is replaced with `-`, and so is a `.` at the start of the title, which would hide the file on macOS; a title too long for a file name is cut.
- `<date>` is the UTC date the session started: the first ten characters of `session.startedAt`, for example `2026-12-04`.

### What a reader refuses

A report passes through the candidate's hands on its way to the interviewer. The seal shows that a file was not changed, and not which app wrote it, so every reader checks the report inside again and refuses a report that breaks any of these, as it refuses an unknown version or an unknown field:

- `invitation` is `null` and `session.isRehearsal` is `false`.
- The invitation inside the report is not a valid invitation.
- A stretch of the timeline has a `toSecond` that is not greater than its `fromSecond`.
- An evidence line has both a `measure` and `services`.
- An app has a finding and `session.isRehearsal` is `true`.
- A finding's `isWithinPolicy` is not what the policy table gives for its `level` under the invitation's `policy`.
- An app with no finding has an icon, or an icon is not what [its section](#the-icon) allows.
- `writtenBy` is missing, or its `version` or `build` is not what [its section](#which-sapiens-wrote-it) allows.
- `version` is `1` and the report has a `cameraAndMicrophone`, or `version` is `2` or `3` and it has none.
- `version` is `2` and `cameraAndMicrophone` has a `finding`, or `version` is `3` and it has none.
- `cameraAndMicrophone` holds a camera line, a sound input, a program by name or a `finding` that is not `null`, and `session.isRehearsal` is `true`.

## The sealed report

At the end of a session under an invitation, the app seals the report to the invitation's `reportKey`. The candidate, who holds only that public key, cannot read the result, and a change to any byte of it makes it unopenable. The interviewer's browser, which holds the reading key, opens it and gets back the core's exact bytes.

The seal is made of four standard pieces, each one provided by the platform on both sides: Web Crypto in the browser and CryptoKit, with Foundation's compression, on the Mac. No cryptography is written by hand, and there no library is added. The Windows host is the exception: it seals with the RustCrypto libraries `p256`, `hkdf`, `sha2` and `aes-gcm`, and packs with `miniz_oxide`, so that the same code can be tested on any system against the cases below; `scripts/check.sh` has the site open what it seals.

| Piece | Choice | In the browser | On the Mac |
|---|---|---|---|
| Key agreement | ECDH on P-256, with a new key pair for every report | `deriveBits` with `ECDH` | `P256.KeyAgreement` |
| Key derivation | HKDF with SHA-256 | `deriveBits` with `HKDF` | `hkdfDerivedSymmetricKey` |
| Sealing | AES-256-GCM, with a tag of 16 bytes | `encrypt` and `decrypt` with `AES-GCM` | `AES.GCM` |
| Packing | Raw DEFLATE (RFC 1951), with no zlib or gzip wrapper | `CompressionStream` and `DecompressionStream` with `deflate-raw` | `NSData.compressed(using: .zlib)` and `decompressed(using: .zlib)` |

P-256 was chosen over X25519 because every browser has had it in Web Crypto for years, while X25519 reached Chrome only in version 133, in 2025.

AES-GCM keeps the length of what it encrypts, and a report with a finding is longer than one without: the evidence takes a few hundred bytes and the app's icon several thousand. A candidate cannot read a sealed report, but could read its size. So the packed report is **padded** before it is sealed, to a whole number of buckets of 16,384 bytes. A session with no finding and one with a finding and its icon both seal to one bucket, and are the same length to the byte.

### The bytes

A sealed report is one run of bytes, 105 more than a whole number of buckets, so at least 16,489:

| Offset | Length | Holds |
|---|---|---|
| 0 | 7 | The marker: `SAPIENS` in ASCII, the bytes `53 41 50 49 45 4E 53`. |
| 7 | 1 | The version of the seal: `02`. Version `01` had no padding and is no longer read. |
| 8 | 16 | The invitation's `id`, as its 16 bytes. |
| 24 | 65 | The ephemeral public key: a P-256 point, uncompressed, written as a `reportKey` is before base64url. |
| 89 | n | The padded report, encrypted. n is a multiple of 16,384. |
| 89 + n | 16 | The tag. |

The first 24 bytes are **the header**. The first 89 bytes, the header and the ephemeral key, are **the clear part**: they are not secret, and they are authenticated.

The padded report, before it is encrypted, is:

| Offset | Length | Holds |
|---|---|---|
| 0 | 4 | The length of the packed report in bytes, as an unsigned number, big-endian. |
| 4 | that length | The packed report. |
| after it | 0 to 16,383 | Bytes of zero, as many as bring the whole to the next multiple of 16,384, and none when it already is one. |

### Sealing

The app, with the report as the core wrote it, the invitation's `id` and its `reportKey`:

1. packs the report with raw DEFLATE;
2. pads the packed report as above;
3. makes a new P-256 key pair, the ephemeral pair, used for this report and never again;
4. agrees a secret: ECDH between the ephemeral private key and the report key. The secret is the X coordinate of the shared point, 32 bytes;
5. derives 44 bytes with HKDF-SHA-256, where the input key is the secret, the salt is the ephemeral public key followed by the report key (130 bytes), and the info is the header (24 bytes). The first 32 bytes are the key and the last 12 are the nonce;
6. encrypts the padded report with AES-256-GCM under that key and nonce, with the clear part (89 bytes) as the additional authenticated data;
7. writes the clear part, the encrypted bytes and the tag, in that order.

The nonce is derived and not stored. That is sound because the key is new for every report: a new ephemeral pair gives a new secret, so no key is ever used with a nonce twice. The invitation's id is bound in twice, in the info of the derivation and in the authenticated data, and the marker and the version with it, so a sealed report moved under another id or another version does not open.

### Opening

A reader, with the bytes and the kept keys it holds, checks in this order and stops at the first refusal:

| Step | Check | Refused as |
|---|---|---|
| 1 | There are at least 105 bytes, and the first 7 are the marker. | `notSealed` |
| 2 | The version is `02`. | `unknownVersion` |
| 3 | A kept key is held for the id in the header. | `noKey` when no kept key is held at all; `otherInvitation` when every one held is for another invitation |
| 4 | The 65 bytes of the ephemeral key are a point on P-256. | `changed` |
| 5 | The secret, the key and the nonce are derived as in sealing, with the reading key in place of the ephemeral private key, and AES-256-GCM opens the rest under the clear part. | `changed` |
| 6 | What was opened is a whole number of buckets and at least one, states a length that fits in it, leaves less than one bucket after the packed report, and holds only zeros there. | `invalid` |
| 7 | The packed report unpacks with raw DEFLATE, to no more than 4,194,304 bytes, and is a report by every rule above. | `invalid` |
| 8 | The report's `invitation` is not `null`, its `id` is the id in the header, its `reportKey` is the report key of the kept key, and its digest, taken as [the kept key's was](#the-report-key-and-the-reading-key), is the digest in the kept key. | `invitationChanged` |

A reader may hold more than one kept key for an invitation: the one the browser stored and one the interviewer gave on the page. It tries each at steps 4 and 5, and the report opens with the one it was sealed to, since the seal opens under no other; it is `changed` when it opens under none. Steps 6 to 8 use the kept key that opened it.

Only after step 8 does a reader say that the report opened unchanged, and show it. Each refusal has plain words on the report page:

| Refusal | Means |
|---|---|
| `notSealed` | These bytes are not a sealed report. |
| `unknownVersion` | The report was sealed by a version of Sapiens this page does not know. |
| `noKey` | This browser holds no key for the invitation the report names. The saved reading key gives it one. |
| `otherInvitation` | The report was made for another invitation than the key that was given. |
| `changed` | The report did not open: it was changed after it was written, or it was sealed to another key than any held for this invitation. The two cannot be told apart. |
| `invalid` | The report opened, and what is inside is not a report this page can read. |
| `invitationChanged` | The report opened, and the invitation inside it is not the one the interviewer made: the session ran under an invitation whose policy, level, times, key or any other field was changed, or the report was sealed under another invitation than the one it reports on. |

A reader that is given plain JSON where a sealed report was expected, the report of a rehearsal for instance, finds no marker at step 1. The report page reads such a file as a plain report and says above it that it was not sealed, so nothing shows that it is unchanged or who wrote it.

### As a file, in a mail draft

A sealed report reaches the interviewer in a mail draft the app opens, addressed to `interviewerEmail`, which the candidate sends. The draft always carries the file `<title> <date>.sapiens`, attached, and the address of the site's report page, where the interviewer chooses it.

It never carries the report as a link. A sealed report is at least 16,489 bytes, which is 21,986 characters as base64url and far past the 2,000 or so that mail carries whole. And a rule that sent short reports as a link and long ones as a file would show the candidate, and anyone who saw the mail, which of the two a report was, which the padding exists to hide.

The report page does read a report from its own address: `https://<site>/report/#<payload>`, where the payload is the bytes of a file as base64url, sealed or plain, read exactly as the same bytes in a file would be. A development build of the app opens the page with a plain report that way ([Building](building.md#reading-a-report-as-the-interviewer)). The part after `#` is never sent to a server by a browser, and the page takes it out of the address once it has read it; the browser's history still keeps the address it was opened with.

### The shared cases

`core/fixtures/formats/sealed-report-cases.json` holds a kept key, the example report sealed to it, and a list of cases: the same bytes changed, cut, moved under another invitation, opened with another key or with none, padded wrongly, sealed around something that is not a report, and sealed around the same report with the policy, the level, the minutes or the start of its invitation changed, each with whether it opens and the refusal when it does not. A case gives the `sealed` bytes as base64url and the `keptKey` the reader holds, or `null` for none; a case that opens gives back the bytes of `report.json`. `core/fixtures/formats/sealed-report-by-cryptokit.json` is the same report sealed by the Mac app's own sealing code, with CryptoKit and Foundation's compression, under `invitation.json`, whose id and report key are those of the kept key, so that the site is tested against what the Mac writes. Every sealed report in these files is one bucket long, so the first file is large.

The keys in these files are test keys, written in the scripts that make the files, and protect nothing. To make the files again:

```sh
node scripts/make-sealed-report-cases.mjs
sh scripts/seal-with-the-app.sh write-the-fixture
```

The first script seals with fixed ephemeral keys, so its cases stay the same from one run to the next for as long as Node packs the report into the same bytes; the second compiles the app's sealing code (`apps/macos/Sapiens/Sealing/`) and makes a new ephemeral key each time, as the app does, so its file changes on every run. Run the first after any change to `report.json`, and the second after the first.

## Time

The core does not read a clock. The host tells it when the session started and ended; everything in between is counted in seconds observed.
