# Features

What Sapiens does today. The macOS app is the only finished host.

## The session

Nothing is read or recorded until the person at the computer **starts a session**, and everything stops when they end it, or when the minutes of the invitation run out. When it stops, the report of the session is saved as a file on their computer. While a session runs, Sapiens's mark is in the menu bar and the Sapiens window, from the Dock, shows the session, so the person being observed can always tell.

## App evidence

The heart of Sapiens. While a session is on, the rules follow every running app, and the report gives each one with:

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

Apps with a finding are listed first, most serious first. The interviewer reads this on the site's report page; the app does not show it to the candidate, during the session or after it (see [the window](#the-window)).

## Camera and microphone

Beside the findings of the apps, the report states which camera and microphone devices were in use on the computer while the session ran, and the level those facts reach together:

- **For each app that used the microphone**, the sound inputs it had and for how long: the built-in microphone, an input that declares itself external or a phone, or an input provided by a program, with the maker of what provides it. A combined device is stated by its parts.
- **For the computer**, each kind of camera that was in use and for how long, and who provides a camera that a program provides. Which app read a camera is not known, and the report says so.
- **That no camera was in use**, when every second could be read, a camera was listed, and none was in use.
- **A program made to change a face or a voice**, when an app carrying such a name used the microphone, stated as a match by name, apart from the sound inputs, on every host.
- **A level, shown as a chip like an app's finding**, with a question to ask under it:

  | Level | When | The question |
  |---|---|---|
  | Software device in use | One kind of software device was stated: a software camera, or a software microphone | Ask what the software camera is and what it was for, or the software microphone, whichever was stated. |
  | Worth a closer look | A software camera and a software microphone in the same session, or a software camera on at the same time as the built-in one | Ask them to switch to the built-in camera and microphone, and see whether the picture and the voice stay the same. |
  | Likely altered camera or voice | Either of those, and a program matched by name as made to change a face or a voice | The same as for Worth a closer look. |

  Only built-in or hardware devices give no level. A device that could not be read, a device listed only as both a microphone and a speaker, and a match by name with no software device never raise it. The report page also says, under "Worth knowing", what else is a software camera and a software microphone, in the two sentences of `core/fixtures/wording/software-devices.json`.

A device provided by a program is what noise removal, a presenter tool and a phone used as a webcam leave too, so every such line says beside it what else reads the same, and none raises or changes the finding of an app. A device has to be in use for [a few seconds](how-it-works.md#the-numbers-in-one-place) before it is stated, and before it counts toward the level. Sapiens reads what each device declares and who provides it, and never opens a camera or a microphone: no picture and no sound is read. The interviewer reads these lines and the level on the report page; the app does not show either to the candidate, and the report of a rehearsal holds no line and no level. [Limitations](limitations.md#camera-and-microphone-devices) says what they do not show, a picture made on a second computer above all.

The macOS app reads them on macOS 26, with no permission of its own. It lists them as not covered on macOS 15. Whether a camera that a program provides was in use it cannot read yet, and lists that as not covered for as long as such a camera is on the Mac ([Limitations](limitations.md#camera-and-microphone-devices) says why). Windows does not read them yet.

## Blind spots

Next to the evidence, the report lists what Sapiens could not see, because "nothing found" means little when the view was blocked:

- connections cannot be seen, because the invitation is at the Standard level, where they are not observed, or because the network observer is not running;
- keyboard focus cannot be read (on macOS, when the permission for it is missing);
- typing, clicks and scrolling cannot be counted;
- whether windows hide from screen sharing cannot be read (on macOS, when the permission for it is missing);
- which sound input each app has cannot be read, or which cameras exist and whether one is in use;
- who provides a camera in use could not be read, or what an app's sound input is;
- more than one display is connected;
- the main display is being mirrored;
- the system is running inside a virtual machine;
- connections were made by a program that could not be named, so they are counted for no app;
- for some time nothing was observed at all, for instance while the computer slept;
- the evidence rules were restarted after an error, so what they saw before is not in the report.

## The window

The macOS app is one window whose content follows the session, and a mark in the menu bar. It keeps no record beside the report.

The candidate is never shown what Sapiens finds. Showing someone live which apps look like hidden assistants, and which behaviour counts, would teach them how to avoid it. So during a session and on the report screen, the app shows the session's state and what is not covered, and nothing about apps or findings. The report of a session is sealed, so the candidate cannot read the file they send, and the report of a rehearsal, which is a file they can read, carries no finding. The interviewer reads the findings, in the report the candidate sends. [Limitations](limitations.md#what-the-seal-shows-and-what-it-does-not) says where this stops.

| Screen | Shows |
|---|---|
| No invitation | What to do first: open the invitation link. |
| Invited | Who is asking and when, what happens next on this Mac (getting ready and what macOS will ask for at the invitation's level, and starting), a one-line reminder of what Sapiens observes and never reads, which the join page gave in full, and the company's policy. The candidate agrees, or says they would rather not. |
| Getting ready | What the session needs and what it will not cover: Accessibility, Screen & System Audio Recording (only to read whether windows hide from screen sharing), where the app is and the network observer at the Full level, and the conditions of the machine the rules will note, such as a second display. The session starts from here, and so does a rehearsal under the invitation. |
| Link refused | Why a link could not be opened, and what to ask for. |
| Rehearsal, in development builds only | A way to run the observing without using up an invitation: that it started, that Sapiens observes, and what would be noted as not covered. Nothing is sent and its report carries no finding. A Release build has no way to start one: what a candidate needs to know before the interview is on the getting-ready screen, where the network observer row says by itself when it has seen a first connection. |
| Session | That the session is running, who it is for, when it ends, and what is not covered right now, so the candidate can fix their setup. Ending it asks first. |
| Report | When the session ran and how it ended, what was not covered, the file it is saved in, sending it, whether the email draft has opened, how to send the file by hand, and that the interviewer reads it. After a rehearsal: that Sapiens works on this Mac, how long it observed and what it did not cover. |
| Remove | What removing Sapiens takes away, with a copy of the reports offered first. |

The menu bar panel says the same in a few lines: who the session is for, when it ends, and what is not covered. Its mark turns orange when something stops being covered after the session's first second.

## What Sapiens does not do

- It does not block, close or interfere with any app.
- It does not read what is typed, said, shown or sent. See [Privacy](privacy.md).
- It does not send anything anywhere. There is no server.
- It does not decide anything. It shows evidence to a person: the interviewer.
