# Features

What Sapiens does today. The macOS app is the only finished host; its interface is being redesigned, so this page describes what it does, not how it looks.

## The session

Nothing is read or recorded until the person at the computer **starts a session**, and everything stops when they end it, or when the minutes of the invitation run out. When it stops, the report of the session is saved as a file on their computer. A menu bar item is always visible and shows whether a session is running, so the person being observed can always tell.

## App evidence

The heart of Sapiens. While a session is on, every running app is listed with:

- **How it is being used**, judged over the last minute:

  | Use | Means |
  |---|---|
  | In active use | You typed, clicked or scrolled in it while it had focus. |
  | In passive use | No input reached it, but it has focus, plays audio, uses the microphone, or is on top and working. |
  | Background activity | It is working (busy processor or new connections) out of view. |
  | Idle | Nothing is happening on any surface. |

- **Its six surfaces**, each marked active or quiet with a short detail: display, focus and input, processor, network, audio, microphone.
- **Privacy flags** for things worth a second look regardless of AI: a window hidden from screen capture, microphone use, work with no window on screen, activity that follows your typing in another app.
- **An AI finding**, only when the evidence supports one, with the evidence written out. See [How it works](how-it-works.md).
- **Time in each kind of use** since the app was first seen in the session.

Apps with a finding are listed first, most serious first.

## Blind spots

Next to the evidence, Sapiens lists what it could not see, because "nothing found" means little when the view was blocked:

- the network observer is not running, so connections are invisible;
- permission to read keyboard focus is missing;
- more than one display is connected;
- the main display is being mirrored;
- the system is running inside a virtual machine.

## The rest of the session record

Beside the evidence, the macOS app keeps a record of the session: which app was in use and when, counts of input, device use and network connections. It holds no screenshots, no screen recordings, no window titles and no web addresses. All of it is local, and all of it is visible to the person being observed on the **What's observed** screen.

| Screen | Shows |
|---|---|
| Live | What is being detected right now, and how. |
| Overview | Time in session today, active and idle time, activity level, counts of key presses and clicks, time per app. |
| Timeline | The sequence of apps in use, by name, with when each started and for how long. |
| Audio & Camera | When each app used the microphone or played audio, and when the camera was on. |
| Network | Which app connected to which host and port, in which direction, and how often. The network extension is set up while getting ready. |
| What's observed | Every kind of data collected, and the permission it depends on. |
| Settings | The idle threshold, where the record and the report files are stored, and deleting the record. Report files are deleted in that folder. |

## What Sapiens does not do

- It does not block, close or interfere with any app.
- It does not read what is typed, said, shown or sent. See [Privacy](privacy.md).
- It does not send anything anywhere. There is no server.
- It does not decide anything. It shows evidence to a person.
