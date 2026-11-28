# Privacy

Sapiens observes a person's computer, so what it reads and what it leaves alone has to be exact.

## Principles

1. **Nothing happens until you clock in.** Outside a session, nothing is read.
2. **Everything stays on your computer.** There is no server, no account and no upload. The rules run locally.
3. **Counts and facts, never contents.** Sapiens reads that something happened, not what it was.
4. **You can always see what is collected**, on the *What's tracked* screen, and delete all of it from *Settings*.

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

The evidence rules keep their history **in memory only**. It is gone when the session ends.

## What the macOS app also records

The macOS app keeps a wider record of a session, as described under [Features](features.md). This part does capture contents, and you should know exactly which:

| Recorded | Contents captured? | Needs |
|---|---|---|
| App in use, window title, page address in a browser | Titles and addresses, yes | Accessibility permission. When a browser does not give the address that way, Sapiens asks the browser itself, and macOS asks you once per browser to allow that |
| Input activity | No. Counts per ten seconds | Nothing |
| Screenshots of every display | **Yes: images of your screen** | Screen Recording permission |
| Screen recording | **Yes: video of your main display.** Off unless you switch it on | Screen Recording permission |
| Microphone, audio and camera use | No. Which app, and when | Nothing |
| Network connections | No. App, host, port, count | The network extension, which you install and approve |

This record is stored in `~/Library/Application Support/Sapiens` and nowhere else.

The activity timeline leaves out Sapiens' own window.

## The network extension

To see which app opened which connection, macOS requires a system extension, which you approve once in System Settings. Sapiens' extension is a content filter that **allows every connection and never looks inside one**: it reports the app, the destination and the port, and nothing else. It only reports while you are clocked in.

## Windows hidden from capture

Sapiens notices windows that exclude themselves from screenshots and screen sharing by asking the system which windows carry that setting. It does not capture them or try to see inside them.

## If you are asked to run Sapiens

You are entitled to know what it does before you agree. In short: it observes which apps are running and how they behave for the length of the session, on your own computer, and shows the result to you first. The macOS app's screenshots and recordings are of your screen, are stored only on your computer, and are listed on the *What's tracked* screen.
