# Privacy

Sapiens observes a person's computer, so what it reads and what it leaves alone has to be exact.

## Principles

1. **Nothing is observed until you start a session**, and observing stops when you end it or when the minutes of the invitation run out, whichever comes first. While a session runs, Sapiens's mark is in the menu bar, and the Sapiens window, from the Dock, shows the session.
2. **Everything stays on your computer.** There is no server, no account and no upload. The rules run locally.
3. **Counts and facts, never contents.** Sapiens reads that something happened, not what it was. It takes no screenshots and no recordings of the screen, and it reads no window titles, no web addresses, no text and no sound.
4. **You can always know what is collected.** This page lists everything the rules read, and [Formats](formats.md#the-report) everything the report holds. While a session runs, the window and the menu bar show that it runs, for whom, until when, and what is not covered right now; they do not show which apps were seen or what was found, which is for the interviewer to read. The report files are ordinary files in a folder that *File › Show Reports in Finder* opens, and you delete them there. The report of a session is sealed for the interviewer, so the file is yours to keep, send or delete, and not to read.

## What the evidence rules read

This is everything that reaches the rules, once a second. The complete definition is one small type, [`SecondSnapshot`](../core/crates/sapiens-domain/src/snapshot.rs).

| Read | Not read |
|---|---|
| Which windows exist, their size, opacity, level, and whether they hide from capture | What a window shows; its title |
| Which app has focus | |
| How many keys, clicks and scrolls happened | Which keys; any text; pointer position |
| How busy each app's processes are | What they are doing |
| That an app opened a connection, and the destination it asked for | Anything sent or received; the path of a URL |
| That an app is playing audio or using the microphone | The audio. The devices are never opened |
| Which sound input devices each app that uses the microphone had, the kind each declares about itself (built in, external, a phone, provided by a program, or a combination of others), and whether the app also plays into the same device | Any sound. The microphone is never opened |
| Which cameras exist, the kind each declares, and whether one is in use | Any picture. The camera is never opened, and nothing says which app read it |
| Who provides a camera or a sound input: the identifier and the maker of the driver or the extension behind it, and whether that is a part of the operating system | The name of any camera or sound input, which can hold a person's name ("Dana's iPhone"); the files of the driver or the extension |
| Who signed an app, where it runs from, which app started it | The app's files |

While a session runs, the evidence rules keep their history **in memory only**. When the session ends, the rules write one thing from it: [the report](formats.md#the-report), which the macOS app saves as a file: sealed for the interviewer when the session ran under an invitation, and byte for byte as the rules wrote it when it was a rehearsal, which the rules write without any finding. After that the rules keep nothing of the session. If the session ends without a report (the app quit unexpectedly, or the report could not be made), the history is discarded and nothing of it is written.

| Session | Report file |
|---|---|
| Under an invitation | `~/Library/Application Support/Sapiens/Reports/<title> <date>.sapiens`, sealed |
| A rehearsal, which only a development build can run | `~/Library/Application Support/Sapiens/Rehearsals/<title> <date>.sapiens.json`, not sealed, with no finding in it |

When you agree to an invitation in the app, the app keeps that invitation, and nothing else, in `~/Library/Application Support/Sapiens/Held invitation.json`, so that quitting, a restart or coming back another day does not ask you to agree again. The file holds the invitation as its link carried it: who is asking and their email address, the title, when, for how long, the policy, the level, and the public key the report will be sealed to. It is deleted when a session under that invitation ends, when you decline the invitation, and when Sapiens is removed. A rehearsal leaves it in place.

The report holds what [Formats](formats.md#the-report) lists and nothing else: the invitation, when the session ran, what could not be seen, which Sapiens wrote it, each app with its time in use and any finding with its evidence, which camera and microphone devices were in use, who provides them and the level they reach together, and which app had focus when.

**The camera and the microphone are never opened.** What the report says about them comes from what the system lists: which devices there are, what each declares about itself, who provides it and whether it is in use. No picture and no sound reaches Sapiens, so it cannot say what a camera showed or what a microphone heard, and it does not try to. These lines, and the level the report gives them together, are for the interviewer: the app does not show them to you while the session runs or after it, and the report of a rehearsal holds no line and no level. A host that cannot read these devices says so, and the report lists them as not covered. The macOS app reads them with no permission of its own: macOS gives these lists to any app, so reading them raises no prompt and the app holds no permission for the camera or the microphone. [Limitations](limitations.md#camera-and-microphone-devices) says where it lists them as not covered.

The report of a session is sealed before it is saved, to a public key that came in the invitation ([Formats](formats.md#the-sealed-report)). Only the interviewer, whose browser holds the other half of that key, can open that file: you cannot, Sapiens on your Mac cannot once it has sealed it, and nobody who gets hold of the file or the mail can. A change to any part of the file makes it unopenable. It is padded before it is sealed, so its size does not show whether it holds a finding. The report of a rehearsal is not sealed, because a rehearsal is sent to nobody, and it is a file you can read: it says when the rehearsal ran, what was not covered and which apps were seen, and holds no finding. [Limitations](limitations.md#what-the-seal-shows-and-what-it-does-not) says what the seal does not do.

The report is not sent by Sapiens. "Send the report" opens a draft in your own mail app, addressed to the interviewer's email address from the invitation, and you press Send. The draft carries the sealed file as an attachment, and the address of the site's report page, where the interviewer chooses the file; no part of the report is in the words of the draft. Once the draft has opened, the app says that it opened and that it is sent when you press Send there. The app always shows the address and the saved file as well, so that you can attach the file to an email yourself, in webmail for instance, and it says so first when no draft can be opened on your Mac. Nothing goes to the project or to any server of its own, because there is none. When the session ends, the app shows you when it ran, how it ended and what could not be seen, and not the findings, which the interviewer reads. A Release build, which is what candidates get, never shows the candidate the findings. Only a development build, which someone builds from the source for themselves, has an action that opens their own report, not sealed, on the site's report page as the interviewer would read it ([Building](building.md#reading-a-report-as-the-interviewer)); even then the report goes to the browser on the same Mac, inside the part of the address that a browser never sends, though that browser's history keeps the address. A later session with the same title on the same day keeps the earlier report: the Mac app and the Windows host save the new one beside it, with ` 2` after the date, ` 3` for a third, and so on. Only a rehearsal, which only a development build of the Mac app runs, replaces the earlier rehearsal of the same title and day.

## What the macOS app keeps

The report files and the held invitation above are everything the macOS app writes. It keeps no record of its own beside them: no log of the apps you used, of your input, of sound or of connections.

Versions before this one kept such a record in `~/Library/Application Support/Sapiens/store.json`. The app deletes that file when it opens.

The macOS app asks for two permissions, on the getting ready screen and only when you press its button, and uses each for one thing:

| Permission | Used for | Never used for |
|---|---|---|
| Accessibility | Knowing which app has keyboard focus | Reading what is in an app |
| Screen & System Audio Recording | Reading whether windows hide from screen sharing | Capturing or reading anything on the screen |

The second needs saying plainly, because of its name. Sapiens asks for it only to read whether windows hide from screen sharing: macOS tells an app without it that every window of every other app hides, so without it that answer is not true. Nothing on the screen is captured or read. Sapiens takes no screenshot, makes no recording and records no system audio; with the permission or without it, all it reads about a window is its size, opacity, level and whether it hides from capture. If you do not give it, the session still runs, no window is taken to be hidden, and the report lists "Windows hidden from screen sharing" as not covered.

Sapiens does not ask any browser for its pages.

## The network extension

To see which app opened which connection, macOS requires a system extension, which you allow once in System Settings, and then allow to filter network content when macOS asks. Without it, a session can still run, and the report says that network connections were not covered. Sapiens' extension is a content filter that **allows every connection and never looks inside one**: for each new connection it reports the program that opened it and where the connection goes (the name the program asked for, or the address when it asked for none), and nothing else. It reports only to the Sapiens app, and only while a session is running or while you are getting ready for one at the full level. Getting ready listens only to show you that the extension works: it keeps one fact, that a connection was seen, and neither the program nor where the connection goes. Once installed the extension stays in place between sessions, and a connection it sees at any other time is dropped and stored nowhere. During a session, what it reports reaches the evidence rules and is kept nowhere else.

## Removing Sapiens

*Remove Sapiens from this Mac…*, in the app menu and on the report, takes away what Sapiens put on the computer. It first offers to keep a copy of your reports and rehearsals in a folder you choose, because they are deleted with the rest. Then it removes the network extension and its filter (macOS may ask for your password), deletes `~/Library/Application Support/Sapiens` with everything in it, and moves the app to the Bin. It does these in that order and stops at the first that cannot be done: it says which, how to do it yourself, and does not quit. What comes after stays in place, so that when the network extension could not be removed (you cancelled the password, or macOS did not answer) your reports are not deleted and the app is still there to try again. A copy of Sapiens outside the Applications folder cannot remove the network extension, which macOS ties to the copy in Applications: it says that the network observer stays and that Sapiens is to be removed from the copy in Applications, and removes the rest. One more thing it cannot do: macOS keeps Sapiens in the lists of the two permissions, and you remove it there, in System Settings › Privacy & Security › Accessibility and in System Settings › Privacy & Security › Screen & System Audio Recording.

## Windows hidden from capture

Sapiens notices windows that exclude themselves from screenshots and screen sharing by asking the system which windows carry that setting. It does not capture them or try to see inside them. macOS answers that question truthfully only to an app with the Screen & System Audio Recording permission, which is the one reason Sapiens asks for it; without it, Sapiens takes no window to be hidden and says that it could not tell.

## What the interviewer's browser keeps

The site has no server and no account, so the key that opens a report has to live with the interviewer. When an invitation is made, the browser makes a key pair for it. The public half travels in the invitation. The private half, the reading key, stays in the browser that made it.

Two things are stored, in the browser's local storage for the site's address. The first is one entry for each invitation made there:

| Name | Value |
|---|---|
| `sapiens.readingKey.<invitation id>` | The invitation's id, the reading key, the public key it belongs to and a digest of the invitation, as one line of text ([Formats](formats.md#the-report-key-and-the-reading-key)) |

The second is the interviewer's own profile, so that the form does not have to be filled in again for every candidate:

| Name | Value |
|---|---|
| `sapiens.interviewerProfile` | The interviewer's name, company, email address and logo, and the length, policy and level they last chose. One entry, replaced each time an invitation is made. The invitation page says when it has filled the form from it, and "Forget them" removes it. |

Nothing else is stored: not the invitation, not its title or time, not the candidate, not a report and not anything a report said. Neither entry is ever sent. The pages make no request that could carry it, which a test of the site holds them to. A browser gives local storage to every page of the same origin, which is the scheme and host of an address: on a domain of its own that is the site alone, and on a GitHub Pages project site it is every other Pages site of the same owner, whose scripts could read the entry ([The site](site.md#what-the-browser-keeps)). It stays until the interviewer clears the site's data in the browser, or until the browser removes it by itself: Safari removes what a site keeps after seven days of use in which the site was not visited, so an invitation made in Safari more than a week before its report arrives needs the saved copy of the key.

The invitation page also offers the same line to save as a backup, as a small text file or copied as text. It is never a link: a key in an address would stay in the browser's history, and in a browser that syncs its history it would be uploaded to that browser's maker. The report page takes the key from the saved file or from a pasted line, by the interviewer's own act, and from nowhere else. Whoever has the key can open the report, so it is for the interviewer to keep and not to pass on, and a key that came from anyone else is not one to give the page. An interviewer who loses both the browser's entry and the saved copy cannot open the report, and neither can anyone else.

A report opened on the report page is read in the browser and kept nowhere: closing the page forgets it.

## Being listed as a company that uses Sapiens

The invitation page sends nothing. Its "Ask to be listed" only opens an email in the interviewer's own mail app, with the company and the interviewer's name and nothing about the candidate or the invitation, which they send themselves if they choose. A company is listed only after someone who can give permission replies from the company's address.

## If you are asked to run Sapiens

You are entitled to know what it does before you agree. In short: it observes which apps are running and how they behave for the length of the session, on your own computer, and saves a report there, sealed so that only the interviewer can open that file, which you send from your own mail app. While it runs, it shows you that the session is running and what it cannot cover; it does not show you what it finds. It reads which camera and microphone devices are in use and whether a program provides them, and it never opens either: no picture and no sound is read. It never captures your screen, and it never reads a window title, a web address, or anything you type or say. What the macOS app keeps is the report files and the invitation you agreed to, stored only on your computer. The report of the session is a file on your computer until you send it, and sending it is always your own act.
