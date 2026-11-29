# The site

The hiring lead and the interviewer never install anything. Everything they do happens on five static pages in [`site/`](../site), which are also the first thing a candidate sees. The pages are plain HTML, CSS and JavaScript modules: no server, no build step, no dependencies, and no request to any other host.

## The pages

| Page | For | What it does |
|---|---|---|
| [`index.html`](../site/index.html) | The hiring lead | Says what Sapiens is, what it observes, what it never reads and what it cannot see, and leads to the invitation page. |
| [`invite/`](../site/invite/index.html) | The interviewer | Makes an invitation from a short form, which asks for the interviewer's email address because the report is addressed to it, and shows the link to send, suggested wording to send with it, and a calendar file. Making the invitation makes its key pair: the public key goes into the link, and the reading key that opens the report is kept in this browser's local storage and offered as a reading link to keep as a backup, to copy or to save as a small text file. The page says where the key is kept, and says so when the browser refused to keep it, since the reading link is then the only thing that opens the report. Copying the link puts it on the clipboard as a short sentence that leads to it, where the app it is pasted in shows rich text, and as the address everywhere else. The policy on AI tools has no default: the form cannot be sent until one is chosen. The company's logo is optional: an image the interviewer chooses is cropped to a square and made small in the browser, so that it can travel inside the link. Under the finished invitation, a quiet "Ask to be listed" opens an email in the interviewer's own mail app asking for their company to be listed among the companies using Sapiens. |
| [`join/`](../site/join/index.html) | The candidate | Where the invitation link lands. Reads the invitation from the part of the link after the `#` and shows who is asking, with the company's logo when it has one, for what, when in the candidate's own time, the policy, what is observed, what is never read, how to get the app and how to say no. Its main action hands the invitation to the app; the other downloads the app. Getting the app is three steps: download it, open it once, which on a Mac that has not seen it means choosing Open Anyway in System Settings within the hour because the app is not notarised, and come back to the page. |
| [`report/`](../site/report/index.html) | The interviewer | Opens a sealed `.sapiens` report, from a file or carried in its own address after the `#`, with the reading key this browser holds for its invitation or the one a reading link gives it, and says plainly whether it opened unchanged or why it did not open: no key in this browser, changed since it was sealed, or made for another invitation. When no key is held, or the key offered is another invitation's, it asks for the reading link in a field, opens the report that was waiting, and keeps the key. A plain `.sapiens.json` report, which is what a rehearsal is, is read as before and shown as not sealed. It shows which Sapiens says it wrote the report, as the app's own statement that nothing confirms, coverage, what was not covered, each finding with the app's own icon beside its name, or a plain mark of its first letter in the same rounded square when the report carries no icon, and its evidence (the AI services an app contacted shown by their marks), how each finding compares with the policy, and which app had focus when. There is no score. A rehearsal is shown as a rehearsal that was sent to nobody. |
| [`details/`](../site/details/index.html) | Anyone | Says in full what Sapiens observes and never reads, what it cannot see, what a finding means and what a candidate is shown. It has no script. Every other page links to it. |

The invitation and the report follow [Formats](formats.md) exactly. Each page refuses anything that does not, and says what was wrong in plain words. The pages refuse what the app refuses, so the join page never shows an invitation the app would then turn away. The invitation page names a problem by the label of the answer it is about. The join page tells the candidate what is wrong and what to do, and nothing more. The report page also lists each field that broke the format, since the interviewer may pass that on.

The report page refuses a report with no invitation unless the session was a rehearsal, a stretch of the timeline that does not end after it starts, and a count of one app's seconds that does not fit in 32 bits, as the app does. It refuses a report whose findings are not placed as the policy table places them, as the app does. It refuses an icon beside an app with no finding, and an icon that is not a PNG within its limit, as the core does. In one place it is stricter than the app: a count of seconds must be a number JavaScript holds exactly (up to 2^53 - 1).

That the pages and the app agree is a test on both sides. [`core/fixtures/formats/`](../core/fixtures/formats) holds the invitation and the report as specified, a list of changes to each with whether the result is accepted, the policy table, and the names of the AI services the core lists. `site/tests/shared-formats.test.js` reads those files and so does a test of the core, and each asserts the same verdict for every case. The samples the other site tests use are read from the same two specified files.

The report page reads a file, or the same bytes carried in its address after the `#`, written in base64url (the URL alphabet, no padding). The mail draft the app opens carries a sealed report that way when it is short enough, and a development build of the macOS app opens the page that way with a plain report, so that whoever builds it can read their own report as the interviewer would ([Building](building.md#reading-a-report-as-the-interviewer)). The page reads what the address carries with the same reader as a file, refuses what it refuses in the same words, and shows what it shows; then it takes the report out of the address with `history.replaceState`, so it does not stay in the address bar or the history. This works in any copy of the site: what comes after the `#` is never sent to a server, and the reader refuses anything that is not a valid report.

Bytes that start with the marker of a sealed report are opened as one, by the seven steps in [Formats](formats.md#opening), and never read as anything else: a sealed report that does not open shows nothing. Bytes without the marker are read as a plain report. A plain report is shown under the words "Not sealed", which say that anyone can write or change one, so a plain file passed off as the report of a session is not mistaken for a sealed one. A sealed report that opened is shown under "Opened unchanged", which also says that the seal does not show which program wrote it ([Limitations](limitations.md#what-the-seal-shows-and-what-it-does-not)). The page does not connect to the candidate's app; a live view of a running session is not built.

## Nothing is sent anywhere

- The invitation is made in the interviewer's browser. Its id comes from the browser's own random number generator, and its key pair from the browser's own Web Crypto.
- The invitation travels inside the link, after the `#`. A browser never sends that part of an address to a server, so the host of the pages does not learn who is interviewing whom.
- The report file is opened and read in the interviewer's browser and is not uploaded. A report carried in the report page's address travels after the `#`, like an invitation, and the page removes it from the address once it has read it.
- "Ask to be listed" on the invitation page sends nothing. It only opens an email to `hello@hexagonal.io`, with the company and the interviewer's name, which the interviewer chooses whether to send from their work address. A company is listed only after someone who can give permission replies from the company's address. The subject, `List <company> among the companies using Sapiens`, is answered by a mail rule, so it keeps that exact form; `listing-request.js` holds it and the address, and a test pins both.
- The pages load only their own files: one stylesheet, their own scripts, and the images in `site/assets/`. They store one thing in the browser, [described below](#the-one-thing-the-browser-keeps). `site/tests/own-files-only.test.js` reads every page, script and stylesheet and fails on an address of another host, on an import from outside the site, on any way of sending, and on any way of storing outside the one module that keeps the reading key. The pages other than the front page also carry a Content-Security-Policy that lets the browser load from the site itself only.

## The one thing the browser keeps

A report comes back sealed to a key pair made with the invitation ([Formats](formats.md#the-report-key-and-the-reading-key)). With no server and no account, the private half can only live in the interviewer's browser.

- **What is stored.** For each invitation made in this browser, one entry in local storage: its name is `sapiens.readingKey.<invitation id>`, and its value is the kept key, which is the invitation's id, the reading key and the report key in one line. Nothing else is stored: no invitation, no report, no name.
- **It is never sent.** Local storage is read only by pages of the site's own address, and those pages make no request that could carry anything. The Content-Security-Policy and the test above hold them to that.
- **The backup.** The invitation page shows the same kept key as a reading link, `…/report/#key=<kept key>`, for the interviewer to copy or to save as a text file. Opening it gives the report page the key in the part of the address a browser sends nowhere; the page keeps it in local storage and takes it out of the address. Pasting it into the field the report page shows when it holds no key does the same.
- **When the browser will not keep it.** A browser can refuse to store, in a private window for instance. The invitation page then says that the key was not kept and that the reading link is the only thing that opens the report. The report page holds a key it could not store until the page is closed, and says so.
- **A key that is kept is not replaced.** A reading link for an invitation whose key this browser already keeps changes nothing, so a link made by someone else cannot put another key in the place of the interviewer's own.
- **Who else could read it.** Local storage belongs to an origin, which is the scheme and host of an address and not its path. A GitHub Pages project site is served at `<owner>.github.io/<repository>/`, so every other site the same owner publishes there shares the origin and its scripts could read these entries. Serving the site from a domain of its own gives it an origin of its own.
- **When it is gone.** Clearing the site's data removes the entry. Without the reading link, the report of that invitation can then not be opened.

## How the code is laid out

All of it is in `site/assets/`. The format logic and the wording are separate from the pages, so that they can be tested without a browser.

Use goes one way. The modules that touch the page (`dom.js`, the two form components and the page modules) may use any other module. Every other module uses neither `dom.js` nor the browser's `document`, `window`, `location`, `navigator` or `history`, and imports no module that does. `site/tests/layering.test.js` holds the list of modules that touch the page and fails when another one does.

| Module | Holds |
|---|---|
| `invitation.js` | Making, checking, encoding and decoding an invitation, and its two link forms. |
| `small-image.js` | Checking a small image written as a `data:` URL against a rule of media types and bytes, which the logo is held to, and writing PNG bytes as such a URL. |
| `email-address.js` | The rule the interviewer's email address is held to. |
| `report-key.js` | The rule a report key is held to: the 65 bytes of an uncompressed P-256 point, as base64url. |
| `reading-key.js` | Making the key pair of an invitation with Web Crypto, writing the kept key and the reading link that carries it, and reading a kept key back from one line or from a reading link. |
| `kept-keys.js` | Keeping a kept key in the browser's local storage and finding the one of an invitation. The one module that stores anything. |
| `kept-key-wording.js` | What the invitation page says about where the reading key is kept, and what the report page says when a reading link gave it a key or gave it none. |
| `reading-link-file.js` | The text file that holds a reading link as a backup, and its name. |
| `sealed-report.js` | Opening a sealed report with Web Crypto and the browser's own `DecompressionStream`, by the seven steps of Formats, or refusing it for one of its six reasons. |
| `report-bytes.js` | Reading the bytes of a report, from a file or from the address: as a sealed report when they start with its marker, as a plain one otherwise, and saying which it was. |
| `logo.js` | The rule a logo is held to, and the square kept of an image. |
| `app-icon.js` | The rule an app's icon in a report is held to. |
| `logo-ladder.js` | The sizes and numbers of colours a logo is tried at when it is made, in order, and keeping the first that fits, or a smaller WebP where the browser writes one. |
| `palette.js` | Reducing an image to a few colours, keeping its transparent parts transparent. |
| `indexed-png.js` | Writing a PNG with a palette, compressed with the browser's own `CompressionStream`. |
| `svg-size.js` | The size to draw an SVG at when it does not give its own. |
| `monogram.js` | The plain mark of a name: its first letter or digit, which stands for a service with no mark and an app with no icon. |
| `service-marks.js` | Which AI services have a mark, the file of each, the plain mark of every other, and how a line's services are said in words. The marks themselves are in `service-marks/`, with a notice of where each came from and under which licence. |
| `invitation-form.js` | Turning the answers in the form into an invitation, or into problems said with the form's own labels. |
| `invitation-refusal.js` | What the join page tells the candidate for each reason an invitation is refused. |
| `report.js` | Checking and reading a report file, including that each finding is placed within or outside the policy as the table in Formats places it. |
| `report-refusal.js` | What the report page tells the interviewer for each reason a report is refused, plain or sealed, including a file that could not be opened, and whether a reading link could answer the refusal. |
| `report-summary.js` | The words and values the report page derives: the title and summary, whether the report opened unchanged or was not sealed, which Sapiens says it wrote it, the coverage, each app's use over the session and, said apart from it, how the app stood when the session ended, whether nothing was found, durations, findings in order of seriousness, the lanes of focus and how a lane is said aloud. |
| `strict-json.js` | Reading JSON as strictly as the app does: a whole number is written without a fraction or an exponent, and no object writes a field twice. |
| `reading-help.js` | The words shown to the interviewer under a finding. |
| `policy.js` | The three policies, each in words with the word it emphasises (the "not" of "AI tools are not allowed.", which the join page sets in bold), and the table that says whether a finding is within one. |
| `observation.js` | The levels of observation, what is observed at each, and what is never read. |
| `wording.js` | The suggested wording. |
| `calendar.js`, `mail-draft.js` | The calendar file, and the link that opens a mail draft, to a recipient or to none. |
| `listing-request.js` | The email that asks for a company to be listed among those using Sapiens: the address it goes to, its subject and body, and the words that offer it. |
| `file-drop.js` | Whether a drag carries files, the words of the place a report file is dropped, and the words that say where a report was read from. |
| `report-fragment.js` | Whether the report page's address carries a reading link or a report after the `#`, and the kept key or the bytes it carries. |
| `days.js`, `time-of-day.js` | Arithmetic on calendar days, and reading and listing times of day, for the two form components. |
| `shape.js`, `base64url.js`, `utf8.js`, `file-name.js`, `local-time.js`, `repository.js` | Small helpers, one thing each. `repository.js` also lists the folders of the site, which a test compares with the folders that exist. |
| `dom.js` | The few things every page does to its elements. Touches the page. |
| `clipboard.js` | Copying text, and copying the invitation link in two forms: as rich text whose words are "Open your Sapiens invitation", leading to the whole address, for an app that pastes rich text, and as the plain address for any other. Touches the page. |
| `date-picker.js`, `time-field.js`, `logo-field.js` | The three components of the invitation form: choosing a day, a start time and the company's logo. They touch the page. |
| `invite-page.js`, `join-page.js`, `report-page.js`, `report-view.js` | The pages themselves: they read the form, the link or the file and fill the page. |
| `sapiens.css` | The one stylesheet, with the colours, type and shapes of the design guideline. |

The join page's "Download Sapiens for Mac" leads to `Sapiens.zip` in the repository's latest release (`https://github.com/<owner>/<repository>/releases/latest/download/Sapiens.zip`), so it always gets the newest build; every release has to carry the app under that name. The address is known only when the site is served as a GitHub Pages project site, where the repository can be told from the address of the page. Anywhere else, including a copy served from your own computer, the button leads to the page's own section on getting the app.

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

[`.github/workflows/pages.yml`](../.github/workflows/pages.yml) publishes `site/` to GitHub Pages on every push to `main` that changes it or the shared format fixtures. It runs the site tests first and uses only GitHub's own Pages actions. The repository's Pages settings must have "GitHub Actions" chosen as the source.

What is published is everything in `site/` except `tests/` and `package.json`: the workflow copies the folder whole and removes those two. A new page is published by adding its folder; nothing in the workflow lists the pages. Add the folder to `FOLDERS_OF_THIS_SITE` in `repository.js` as well, which a test checks. Nothing outside `site/` is published, which is why the images the pages use are copied into `site/assets/`.
