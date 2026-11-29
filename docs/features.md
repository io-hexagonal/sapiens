# Features

What Sapiens does today. The macOS app is the only finished host.

## The session

Nothing is read or recorded until the person at the computer **starts a session**, and everything stops when they end it, or when the minutes of the invitation run out. When it stops, the report of the session is saved as a file on their computer. While a session runs, Sapiens's mark is in the menu bar and the Sapiens window, from the Dock, shows the session, so the person being observed can always tell.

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

- connections cannot be seen, because the invitation is at the Standard level, where they are not observed, or because the network observer is not running;
- permission to read keyboard focus is missing;
- permission to read whether windows hide from screen sharing is missing;
- more than one display is connected;
- the main display is being mirrored;
- the system is running inside a virtual machine;
- the evidence rules were restarted after an error, so what they saw before is not in the report.

## The window

The macOS app is one window whose content follows the session, and a mark in the menu bar. It keeps no record beside the report: what it shows is what the rules see now, and then the report.

| Screen | Shows |
|---|---|
| No invitation | What to do first: open the invitation link. A rehearsal alone can be started from here. |
| Invited | Who is asking and when, what Sapiens observes and what it never reads at the invitation's level, and the company's policy. The candidate agrees, or says they would rather not. |
| Getting ready | What the session needs and what it will not cover: Accessibility, Screen & System Audio Recording (only to read whether windows hide from screen sharing), where the app is and the network observer at the Full level, and the conditions of the machine the rules will note, such as a second display. The session starts from here, and so does a rehearsal under the invitation. |
| Link refused | Why a link could not be opened, and what to ask for. |
| Rehearsal | What would be reported, from the computer as it is now. Nothing is sent. |
| Session | What Sapiens sees now, who the session is for and when it ends. Ending it asks first. |
| Report | The report as the interviewer will read it, the file it is saved in, and sending it. After a rehearsal, where each finding would fall against the policy. |
| Remove | What removing Sapiens takes away, with a copy of the reports offered first. |

The menu bar panel says the same in a few lines: who the session is for, when it ends, the findings and what is not covered. Its mark turns orange when something stops being covered after the session's first second.

## What Sapiens does not do

- It does not block, close or interfere with any app.
- It does not read what is typed, said, shown or sent. See [Privacy](privacy.md).
- It does not send anything anywhere. There is no server.
- It does not decide anything. It shows evidence to a person.
