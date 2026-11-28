# The site

The hiring lead and the interviewer never install anything. Everything they do happens on four static pages in [`site/`](../site), which are also the first thing a candidate sees. The pages are plain HTML, CSS and JavaScript modules: no server, no build step, no dependencies, and no request to any other host.

## The pages

| Page | For | What it does |
|---|---|---|
| [`index.html`](../site/index.html) | The hiring lead | Says what Sapiens is, what it observes, what it never reads and what it cannot see, and leads to the invitation page. |
| [`invite/`](../site/invite/index.html) | The interviewer | Makes an invitation from a short form and shows the link to send, suggested wording to send with it, and a calendar file. The policy on AI tools has no default: the form cannot be sent until one is chosen. |
| [`join/`](../site/join/index.html) | The candidate | Where the invitation link lands. Reads the invitation from the part of the link after the `#` and shows who is asking, for what, when in the candidate's own time, the policy, what is observed, what is never read, and how to say no. Its main action hands the invitation to the app. |
| [`report/`](../site/report/index.html) | The interviewer | Opens a `.sapiens.json` report file and shows coverage, what was not covered, each finding with its evidence, how each finding compares with the policy, and which app had focus when. There is no score. A rehearsal is shown as a rehearsal that was sent to nobody. |

The invitation and the report follow [Formats](formats.md) exactly. Each page refuses anything that does not, and says what was wrong in plain words. The pages refuse what the app refuses, so the join page never shows an invitation the app would then turn away. The invitation page names a problem by the label of the answer it is about. The join page tells the candidate what is wrong and what to do, and nothing more. The report page also lists each field that broke the format, since the interviewer may pass that on.

The report page reads a file. It does not connect to the candidate's app; a live view of a running session is not built.

## Nothing is sent anywhere

- The invitation is made in the interviewer's browser. Its id comes from the browser's own random number generator.
- The invitation travels inside the link, after the `#`. A browser never sends that part of an address to a server, so the host of the pages does not learn who is interviewing whom.
- The report file is read in the interviewer's browser and is not uploaded.
- The pages load only their own files: one stylesheet, their own scripts, and the images in `site/assets/`. They store nothing in the browser.

## How the code is laid out

All of it is in `site/assets/`. The format logic is separate from the pages, so that it can be tested without a browser.

| Module | Holds |
|---|---|
| `invitation.js` | Making, checking, encoding and decoding an invitation, and its two link forms. |
| `invitation-form.js` | Turning the answers in the form into an invitation, or into problems said with the form's own labels. |
| `report.js` | Checking and reading a report file, including that each finding is placed within or outside the policy as the table in Formats places it. |
| `report-summary.js` | The words and values the report page derives: the title and summary, each app's use, whether nothing was found, durations, findings in order of seriousness, the lanes of focus. |
| `strict-json.js` | Reading JSON as strictly as the app does: a whole number is written without a fraction or an exponent, and no object writes a field twice. |
| `reading-help.js` | The words shown to the interviewer under a finding. |
| `policy.js` | The three policies and the table that says whether a finding is within one. |
| `calendar.js` | The calendar file. |
| `wording.js`, `observation.js` | The suggested wording, and the lists of what is observed and never read. |
| `shape.js`, `base64url.js`, `local-time.js`, `repository.js`, `dom.js` | Small helpers, one thing each. |
| `invite-page.js`, `join-page.js`, `report-page.js`, `report-view.js` | The pages themselves: they read the form, the link or the file and fill the page. |
| `sapiens.css` | The one stylesheet, with the colours, type and shapes of the design guideline. |

The join page links to the repository's releases only when the site is served as a GitHub Pages project site, where the address of the repository can be told from the address of the page. Anywhere else it names the releases page in words.

## Running the tests

The tests need Node 20 or later and nothing else.

```sh
cd site && node --test
```

`sh scripts/check.sh` runs them as one of its steps, and says so when it skips them because Node is not installed.

## Looking at the pages locally

Browsers do not load JavaScript modules from a `file://` address, so serve the folder from your own computer, for example:

```sh
cd site && python3 -m http.server 8000
```

Then open `http://localhost:8000/`.

## Publishing

[`.github/workflows/pages.yml`](../.github/workflows/pages.yml) publishes `site/` to GitHub Pages on every push to `main` that changes it. It runs the site tests first and uses only GitHub's own Pages actions. The repository's Pages settings must have "GitHub Actions" chosen as the source.

What is published is the four pages and `site/assets/`, gathered into a folder of their own before the upload. The tests and `package.json` are not published. A new page must be added to that step of the workflow. Nothing outside `site/` is published, which is why the images the pages use are copied into `site/assets/`.
