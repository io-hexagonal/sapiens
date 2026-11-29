# Privacy

Sapiens observes a person's computer, so what it reads and what it leaves alone has to be exact.

## Principles

1. **Nothing is observed until you start a session**, and observing stops when you end it or when the minutes of the invitation run out, whichever comes first. While a session runs, Sapiens's mark is in the menu bar, and the Sapiens window, from the Dock, shows the session.
2. **Everything stays on your computer.** There is no server, no account and no upload. The rules run locally.
3. **Counts and facts, never contents.** Sapiens reads that something happened, not what it was. It takes no screenshots and no recordings of the screen, and it reads no window titles, no web addresses, no text and no sound.
4. **You can always know what is collected.** This page lists everything the rules read, and [Formats](formats.md#the-report) everything the report holds. While a session runs, the window and the menu bar show that it runs, for whom, until when, and what is not covered right now; they do not show which apps were seen or what was found, which is for the interviewer to read. The report files are ordinary files in a folder that *File › Show Reports in Finder* opens, and you delete them there.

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
| Who signed an app, where it runs from, which app started it | The app's files |

While a session runs, the evidence rules keep their history **in memory only**. When the session ends, the rules write one thing from it: [the report](formats.md#the-report), which the macOS app saves as a file, byte for byte as the rules wrote it. After that the rules keep nothing of the session. If the session ends without a report (the app quit unexpectedly, or the report could not be made), the history is discarded and nothing of it is written.

| Session | Report file |
|---|---|
| Under an invitation | `~/Library/Application Support/Sapiens/Reports/<title> <date>.sapiens.json` |
| A rehearsal | `~/Library/Application Support/Sapiens/Rehearsals/<title> <date>.sapiens.json` |

When you agree to an invitation in the app, the app keeps that invitation, and nothing else, in `~/Library/Application Support/Sapiens/Held invitation.json`, so that quitting, a restart or coming back another day does not ask you to agree again. The file holds the invitation as its link carried it: who is asking, the title, when, for how long, the policy and the level. It is deleted when a session under that invitation ends, when you decline the invitation, and when Sapiens is removed. A rehearsal leaves it in place.

The report holds what [Formats](formats.md#the-report) lists and nothing else: the invitation, when the session ran, what could not be seen, each app with its time in use and any finding with its evidence, and which app had focus when. It is not sent anywhere: you send it to the interviewer yourself. When the session ends, the app shows you when it ran, how it ended and what could not be seen, and not the findings, which the interviewer reads. A Release build, which is what candidates get, never shows the candidate the findings. Only a development build, which someone builds from the source for themselves, has an action that opens their own report on the site's report page as the interviewer would read it ([Building](building.md#reading-a-report-as-the-interviewer)); even then the report goes to the browser on the same Mac, inside the part of the address that a browser never sends. A later session with the same title on the same day replaces the earlier file.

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

To see which app opened which connection, macOS requires a system extension, which you allow once in System Settings, and then allow to filter network content when macOS asks. Without it, a session can still run, and the report says that network connections were not covered. Sapiens' extension is a content filter that **allows every connection and never looks inside one**: for each new connection it reports the program that opened it, the host, the port, the direction and the transport, and nothing else. It reports only to the Sapiens app, and only while a session is running. Once installed it stays in place between sessions, and a connection it sees while no session is running is dropped and stored nowhere. During a session, what it reports reaches the evidence rules and is kept nowhere else.

## Removing Sapiens

*Remove Sapiens from this Mac…*, in the app menu and on the report, takes away what Sapiens put on the computer. It first offers to keep a copy of your reports and rehearsals in a folder you choose, because they are deleted with the rest. Then it removes the network extension and its filter (macOS may ask for your password), deletes `~/Library/Application Support/Sapiens` with everything in it, and moves the app to the Bin. If one of these cannot be done, it says which and how to do it yourself, and does not quit. One thing it cannot do: macOS keeps Sapiens in the lists of the two permissions, and you remove it there, in System Settings › Privacy & Security › Accessibility and in System Settings › Privacy & Security › Screen & System Audio Recording.

## Windows hidden from capture

Sapiens notices windows that exclude themselves from screenshots and screen sharing by asking the system which windows carry that setting. It does not capture them or try to see inside them. macOS answers that question truthfully only to an app with the Screen & System Audio Recording permission, which is the one reason Sapiens asks for it; without it, Sapiens takes no window to be hidden and says that it could not tell.

## Being listed as a company that uses Sapiens

The invitation page sends nothing. Its "Ask to be listed" only opens an email in the interviewer's own mail app, with the company and the interviewer's name and nothing about the candidate or the invitation, which they send themselves if they choose. A company is listed only after someone who can give permission replies from the company's address.

## If you are asked to run Sapiens

You are entitled to know what it does before you agree. In short: it observes which apps are running and how they behave for the length of the session, on your own computer, and saves a report there that you send to the interviewer. While it runs, it shows you that the session is running and what it cannot cover; it does not show you what it finds. It never captures your screen, and it never reads a window title, a web address, or anything you type or say. What the macOS app keeps is the report files and the invitation you agreed to, stored only on your computer. The report of the session is a file on your computer until you send it.
