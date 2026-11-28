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
| `startsAt` | When the interview starts, as UTC in ISO 8601 with a `Z`. |
| `minutes` | How long the session may run. 5 to 480. |
| `policy` | Whether the candidate may use AI tools: `notAllowed`, `allowedIfDisclosed` or `allowed`. There is no default; the interviewer chooses. |
| `level` | How much Sapiens is asked to see: `standard` (no network observer) or `full`. |

### As a link

The invitation travels as a link. The payload is the JSON above, encoded as UTF-8 and then base64url without padding.

| Form | Used for |
|---|---|
| `https://<site>/join/#<payload>` | What the interviewer sends. The part after `#` is never sent to a server. |
| `sapiens://invite/<payload>` | What the join page opens, to hand the invitation to the app. |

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
  "invitation": { "version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "interviewer": "Dana Okafor", "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45, "policy": "notAllowed", "level": "standard" },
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
      "usageAtTheEnd": "background",
      "usageAtTheEndLabel": "Background activity",
      "secondsByUsage": [ { "usage": "background", "label": "Background activity", "seconds": 1860 } ],
      "microphoneSeconds": 1802,
      "finding": {
        "level": "hiddenAssistant",
        "label": "Likely hidden AI assistant",
        "isWithinPolicy": false,
        "evidence": [
          { "seen": "Contacted listed AI services", "measure": "OpenAI, Deepgram" },
          { "seen": "Had windows that screen capture cannot see", "measure": "28m 10s" },
          { "seen": "Not signed by any developer", "measure": null }
        ]
      }
    }
  ],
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
| `session.secondsCovered` | How many seconds were observed. |
| `notCovered` | What could not be seen. `what` names it in a few words; `detail` is one sentence. Empty when everything was in view. |
| `apps` | Every app seen, most actively used first. |
| `apps[].secondsByUsage` | The app's use over the whole session: the seconds it spent in each kind of use, `activeUse`, `passiveUse`, `background` or `idle`, most active kind first. A kind it spent no second in is left out. `label` is the kind in words. |
| `apps[].usageAtTheEnd` | The kind of use the app was in during the last second observed. It says how the app stood when the session ended and nothing about the time before: an app in active use for most of a session and quiet in its last minutes is `idle` here. An app that had been quiet long enough to be forgotten is `idle`. |
| `apps[].usageAtTheEndLabel` | `usageAtTheEnd` in words. |
| `apps[].microphoneSeconds` | Seconds the app used the microphone. `0` when it never did. |
| `apps[].finding` | `null`, or the AI finding. |
| `finding.level` | `aiUse`, `suspected` or `hiddenAssistant`. |
| `finding.isWithinPolicy` | Whether the invitation's policy allows this, by the table above. `false` in a rehearsal with no invitation. A report that places a finding differently from the table is refused. |
| `finding.evidence` | What was seen, one line each. `seen` is the fact, in the past tense. `measure` is how much of it (a duration, a count, a list of names) or `null`. |
| `timeline` | Which app had focus, and when, in seconds from the start of the session. Names apps and nothing inside them. Stretches with no app in focus are left out. Every stretch has a length: its `toSecond` is greater than its `fromSecond`. |

### As a file

A report saved to disk is the JSON above, byte for byte as the core wrote it, in a file named `<title> <date>.sapiens.json`.

- `<title>` is the invitation's `title`. A rehearsal with no invitation is titled `Rehearsal`. A character a file name cannot hold is replaced with `-`, and a title too long for a file name is cut.
- `<date>` is the UTC date the session started: the first ten characters of `session.startedAt`, for example `2026-12-04`.

### What a reader refuses

A report passes through the candidate's hands on its way to the interviewer, so every reader checks it again and refuses a report that breaks any of these, as it refuses an unknown version or an unknown field:

- `invitation` is `null` and `session.isRehearsal` is `false`.
- The invitation inside the report is not a valid invitation.
- A stretch of the timeline has a `toSecond` that is not greater than its `fromSecond`.
- A finding's `isWithinPolicy` is not what the policy table gives for its `level` under the invitation's `policy`, or is `true` when there is no invitation.

## Time

The core does not read a clock. The host tells it when the session started and ended; everything in between is counted in seconds observed.
