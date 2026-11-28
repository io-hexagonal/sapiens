# Privacy

Sapiens observes a person's computer, so what it reads and what it leaves alone has to be exact.

## Principles

1. **Nothing is observed until you start a session**, and observing stops when you end it. A menu bar item shows whether a session is running.
2. **Everything stays on your computer.** There is no server, no account and no upload. The rules run locally.
3. **Counts and facts, never contents.** Sapiens reads that something happened, not what it was. It takes no screenshots and no recordings of the screen, and it reads no window titles, no web addresses, no text and no sound.
4. **You can always see what is collected**, on the *What's observed* screen, and delete all of it from *Settings*.

## What the evidence rules read

This is everything that reaches the rules, once a second. The complete definition is one small type, [`SecondSnapshot`](../core/crates/sapiens-domain/src/snapshot.rs).

| Read | Not read |
|---|---|
| Which windows exist, their size, opacity, level, and whether they hide from capture | What a window shows; its title |
| Which app has focus | |
| How many keys, clicks and scrolls happened | Which keys; any text; pointer position |
| How busy each app's processes are | What they are doing |
| That an app opened a connection, and the host it asked for | Anything sent or received; the path of a URL |
| That an app is playing audio or using the microphone | The audio. The devices are never opened |
| Who signed an app, where it runs from, which app started it | The app's files |

The evidence rules keep their history **in memory only**; it is never written to disk. The macOS app stops showing it when the session ends, and discards it when the next session starts or the app quits.

## What the macOS app also records

Beside what the rules read, the macOS app keeps a record of the session, as described under [Features](features.md). Like the rules, it holds counts and facts and never contents. This is all of it:

| Recorded | What it holds | What it never holds | Needs |
|---|---|---|---|
| Sessions | When each session started and ended | | Nothing |
| Activity timeline | Which app was in use, by name, and when; when you were idle | Window titles, web addresses, anything a window shows | Nothing. With the Accessibility permission it also follows keyboard focus when that moves to a panel or overlay |
| Input activity | Counts of key presses, clicks, pointer movements and scrolls per ten seconds | Which keys; any text; where the pointer was | Nothing |
| Microphone, audio and camera use | Which app used the microphone or played audio, and when; when the camera was on | Any audio or video. The devices are never opened | Nothing |
| Network connections | App, host, port, direction, transport (TCP or UDP), how many, first and last seen | Anything sent or received; the path of a URL | The network extension, which you install and approve |

The host is the name the app asked for, or the numeric address when it asked for none.

This record is stored in `~/Library/Application Support/Sapiens` and nowhere else. It stays there until you delete it from *Settings*.

The activity timeline leaves out Sapiens' own window.

The macOS app asks for one permission, Accessibility, and uses it for one thing: to know which app has keyboard focus. It does not ask for the Screen Recording permission and does not ask any browser for its pages.

## The network extension

To see which app opened which connection, macOS requires a system extension, which you approve once in System Settings. Sapiens' extension is a content filter that **allows every connection and never looks inside one**: for each new connection it reports the program that opened it, the host, the port, the direction and the transport, and nothing else. It reports only to the Sapiens app, and only while a session is running. Once installed it stays in place between sessions, and a connection it sees while no session is running is dropped and stored nowhere.

## Windows hidden from capture

Sapiens notices windows that exclude themselves from screenshots and screen sharing by asking the system which windows carry that setting. It does not capture them or try to see inside them.

## If you are asked to run Sapiens

You are entitled to know what it does before you agree. In short: it observes which apps are running and how they behave for the length of the session, on your own computer, and shows the result to you first. It never captures your screen, and it never reads a window title, a web address, or anything you type or say. What the macOS app keeps is stored only on your computer and is listed on the *What's observed* screen.
