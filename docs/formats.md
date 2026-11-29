# Formats

Two things travel between a company and a candidate: an invitation going out and a report coming back. This page is the contract for both. The app, the core and the web pages all follow it, and each refuses anything that does not.

Both are JSON, with camelCase field names. Both carry a `version`. A reader refuses a version it does not know and any field it does not know, so a mistake is an error and never a silent default.

## The invitation

An invitation says who is asking, for what, when, and under which rules. The interviewer makes it in the browser; nothing is stored anywhere.

```json
{
  "version": 1,
  "id": "q3J8m0Yw2bq1sVfXkT9cUA",
  "company": "Northwind",
  "logo": null,
  "interviewer": "Dana Okafor",
  "title": "Senior engineer interview",
  "startsAt": "2026-12-04T10:00:00Z",
  "minutes": 45,
  "policy": "notAllowed",
  "level": "standard"
}
```

| Field | Meaning |
|---|---|
| `version` | `1`. |
| `id` | 16 random bytes, base64url without padding. Ties a report to this invitation. |
| `company`, `interviewer`, `title` | Shown to the candidate. Each 1 to 120 characters. |
| `logo` | The company's logo, or `null` when the interviewer added none. Shown beside the company's name. [Its own section](#the-logo) says what it may hold. |
| `startsAt` | When the interview starts, as UTC in ISO 8601 with a `Z`. |
| `minutes` | How long the session may run. 5 to 480. |
| `policy` | Whether the candidate may use AI tools: `notAllowed`, `allowedIfDisclosed` or `allowed`. There is no default; the interviewer chooses. |
| `level` | How much Sapiens is asked to see: `standard` (no network observer) or `full`. |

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

The payload of the invitation above is 306 characters. A logo adds to it: one at the limit of 768 bytes makes the payload 1,699 characters, so the link a candidate receives is about 1,750 characters with the address of the site in front (1,739 at `https://example.github.io/sapiens/join/`). The limit is set so that a link with a logo stays under the 2,000 or so characters that mail apps carry. The mail draft the invitation page opens holds the suggested wording and the link, so it is about 2,000 characters without a logo and about 3,400 with one at the limit; some mail apps cut a `mailto:` draft at about 2,000 characters, and an interviewer whose draft arrives without the end of the link copies the link instead.

A link that cannot be opened is refused for one of four reasons, which the join page and the app both use, each with the problems found:

| Reason | When |
|---|---|
| `missing` | The link carries no invitation: it is neither form above, or nothing follows the `#` or `invite/`. |
| `unreadable` | The payload is not base64url without padding, not UTF-8, or not JSON. |
| `unknownVersion` | The JSON is an object whose `version` is not one this reader knows. |
| `invalid` | Anything else this page says an invitation must be. |

`core/fixtures/formats/invitation-cases.json` gives the reason for every refused case, and the core, the site and the app are each tested against it.

## What the policy means for a finding

The rules produce the same findings whatever the policy. The policy decides whether a finding is within what the interviewer allowed.

| Finding | `notAllowed` | `allowedIfDisclosed` | `allowed` |
|---|---|---|---|
| Uses AI services | outside | within, shown for comparison with what the candidate disclosed | within |
| Worth a closer look | outside | outside | outside |
| Likely hidden AI assistant | outside | outside | outside |

A tool kept out of sight is never within policy.

## The report

A report is what a session produced. The core assembles it and writes it; the app saves the bytes the core wrote, adds nothing to them and removes nothing from them. It holds no screenshots, no window titles, no web addresses and nothing a person typed or said.

```json
{
  "version": 1,
  "invitation": { "version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "logo": null, "interviewer": "Dana Okafor", "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45, "policy": "notAllowed", "level": "standard" },
  "session": {
    "startedAt": "2026-12-04T10:02:11Z",
    "endedAt": "2026-12-04T10:45:00Z",
    "endedBy": "schedule",
    "isRehearsal": false,
    "secondsCovered": 2569
  },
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
  "partsOfTheOperatingSystemLeftOut": 14,
  "timeline": [
    { "app": "Meeting", "fromSecond": 0, "toSecond": 131 },
    { "app": "Editor", "fromSecond": 131, "toSecond": 2569 }
  ]
}
```

| Field | Meaning |
|---|---|
| `invitation` | The invitation this session ran under, exactly as received. Required unless the session is a rehearsal: only a rehearsal run with no invitation has `null` here. |
| `session.endedBy` | `schedule` when the time ran out, `candidate` when the candidate ended it. |
| `session.isRehearsal` | A rehearsal is never sent to anyone. A report viewer shows it only as a rehearsal. |
| `session.secondsCovered` | How many seconds were observed. When the rules were restarted after an error, only the seconds after the last restart: what was seen before then is not in the report, and `notCovered` says so in a line whose `what` is "The evidence rules". |
| `notCovered` | What could not be seen. `what` names it in a few words; `detail` is one sentence. Empty when everything was in view. A session at the `standard` level, and a rehearsal with no invitation, which runs at that level, does not observe the network: its `Network connections` line says `Not observed at the Standard level.`, a fact of the level rather than a loss. |
| `apps` | Every app seen, most actively used first, except the parts of the operating system counted in `partsOfTheOperatingSystemLeftOut`. |
| `apps[].icon` | The app's own icon, or `null`. Only an app with a finding carries one, and only when the host could read it: a program outside any app bundle, such as a command-line tool or a helper run on its own, has none, and the report never puts another image in its place. [Its own section](#the-icon) says what it may hold. |
| `apps[].secondsByUsage` | The app's use over the whole session: the seconds it spent in each kind of use, `activeUse`, `passiveUse`, `background` or `idle`, most active kind first. A kind it spent no second in is left out. `label` is the kind in words. |
| `apps[].usageAtTheEnd` | The kind of use the app was in during the last second observed. It says how the app stood when the session ended and nothing about the time before: an app in active use for most of a session and quiet in its last minutes is `idle` here. An app that had been quiet long enough to be forgotten is `idle`. |
| `apps[].usageAtTheEndLabel` | `usageAtTheEnd` in words. |
| `apps[].microphoneSeconds` | Seconds the app used the microphone. `0` when it never did. |
| `apps[].finding` | `null`, or the AI finding. |
| `finding.level` | `aiUse`, `suspected` or `hiddenAssistant`. |
| `finding.isWithinPolicy` | Whether the invitation's policy allows this, by the table above. `false` in a rehearsal with no invitation. A report that places a finding differently from the table is refused. |
| `finding.evidence` | What was seen, one line each. `seen` is the fact, in the past tense. `measure` is how much of it (a duration, a count, a list of program names) or `null`. `services` names the listed AI services the line is about, in the order they were first contacted, and is empty for every other line. A line has a measure or names services, never both: the services are its measure. |
| `services[]` | A name from [the core's list of AI services](../core/fixtures/formats/listed-ai-services.json), exactly as written there. A reader shows each by the service's mark in place of its name, or by a plain mark of its first letter when it has none, and keeps the name as what a screen reader says and what a pointer resting on the mark shows; [Service marks](../site/assets/service-marks/NOTICE.md) says which services have one and where each came from. |
| `partsOfTheOperatingSystemLeftOut` | How many apps were left out of `apps` because the host said they are parts of the operating system, they were never in active or passive use, and they did nothing that bears on an AI finding. A whole number from 0 to 4294967295. [How it works](how-it-works.md#the-session-and-its-report) has the rule. |
| `timeline` | Which app had focus, and when, in seconds from the start of the session. Names apps and nothing inside them. Stretches with no app in focus are left out, and so is the time before the rules were last restarted, which keeps the stretches after it in their place. Every stretch has a length: its `toSecond` is greater than its `fromSecond`. |

### The icon

The icon travels inside the report, because the interviewer's browser cannot see the candidate's Mac. It is a `data:` URL written exactly as `data:image/png;base64,…`, and every reader refuses one that:

- names any media type other than `image/png`, or writes it any other way (a WebP, which a logo may be, is not an icon);
- is not standard base64 with its padding, or holds a space or a line break;
- holds more than 8,192 bytes of image, counted after decoding;
- does not start with the eight bytes of a PNG.

These are the logo's checks with one media type and a larger limit, and the readers check no more of the image than its signature. The icon in the example above is a PNG of one pixel, to keep the example short.

The macOS app reads the icon of the app bundle a program belongs to, only for apps whose origin the core asks about, and keeps it for each bundle. It draws it at 64 by 64 pixels, twice the 32 points it is shown at, and writes it as a PNG with every colour. When that is over 8,192 bytes it draws it at 56, 48, 40 and then 32 pixels, keeping the first that fits; 32 pixels always fit. The icons of the apps on one Mac came to 3 to 8 KB at 64 pixels, so nearly every one keeps its full size. The core copies the icon into the report only for an app with a finding, so a report carries a few icons at most. Whoever shows the icon shows it in a rounded square, scaled to fit and never stretched, and shows a plain mark of the app's first letter in the same square when there is none.

### As a file

A report saved to disk is the JSON above, byte for byte as the core wrote it, in a file named `<title> <date>.sapiens.json`.

- `<title>` is the invitation's `title`. A rehearsal with no invitation is titled `Rehearsal`. A character a file name cannot hold is replaced with `-`, and a title too long for a file name is cut.
- `<date>` is the UTC date the session started: the first ten characters of `session.startedAt`, for example `2026-12-04`.

### What a reader refuses

A report passes through the candidate's hands on its way to the interviewer, so every reader checks it again and refuses a report that breaks any of these, as it refuses an unknown version or an unknown field:

- `invitation` is `null` and `session.isRehearsal` is `false`.
- The invitation inside the report is not a valid invitation.
- A stretch of the timeline has a `toSecond` that is not greater than its `fromSecond`.
- An evidence line has both a `measure` and `services`.
- A finding's `isWithinPolicy` is not what the policy table gives for its `level` under the invitation's `policy`, or is `true` when there is no invitation.
- An app with no finding has an icon, or an icon is not what [its section](#the-icon) allows.

## Time

The core does not read a clock. The host tells it when the session started and ended; everything in between is counted in seconds observed.
