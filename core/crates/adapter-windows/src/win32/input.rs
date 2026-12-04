// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;

use sapiens_ports::driven::InputTotals;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS,
    RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostThreadMessageW, RegisterClassW,
    UnregisterClassW, HWND_MESSAGE, MSG, RI_KEY_BREAK, RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_HWHEEL,
    RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_WHEEL,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT, WM_QUIT, WNDCLASSW,
};

use crate::key_press::is_counted_as_a_key;

const PAGE_OF_GENERIC_DESKTOP_DEVICES: u16 = 0x01;
const USAGE_OF_A_MOUSE: u16 = 0x02;
const USAGE_OF_A_KEYBOARD: u16 = 0x06;
const BUTTONS_PRESSED: u32 = RI_MOUSE_LEFT_BUTTON_DOWN
    | RI_MOUSE_RIGHT_BUTTON_DOWN
    | RI_MOUSE_MIDDLE_BUTTON_DOWN
    | RI_MOUSE_BUTTON_4_DOWN
    | RI_MOUSE_BUTTON_5_DOWN;
const WHEELS_TURNED: u32 = RI_MOUSE_WHEEL | RI_MOUSE_HWHEEL;
const BYTES_READ_WHEN_THE_READING_FAILED: u32 = u32::MAX;
const NAME_OF_THE_WINDOW_CLASS: PCWSTR = w!("SapiensInputCounts");

static KEYS: AtomicU32 = AtomicU32::new(0);
static CLICKS: AtomicU32 = AtomicU32::new(0);
static SCROLLS: AtomicU32 = AtomicU32::new(0);
static IS_COUNTING: AtomicBool = AtomicBool::new(false);
static COUNTING: Mutex<Counting> = Mutex::new(Counting { sources_counting: 0, thread_that_counts: None });

struct Counting {
    sources_counting: usize,
    thread_that_counts: Option<ThreadThatCounts>,
}

struct ThreadThatCounts {
    id: u32,
    thread: JoinHandle<()>,
}

pub(crate) fn start_counting() {
    let mut counting = COUNTING.lock().unwrap_or_else(PoisonError::into_inner);
    counting.sources_counting = counting.sources_counting.saturating_add(1);
    if counting.thread_that_counts.is_none() {
        counting.thread_that_counts = thread_that_counts();
    }
}

pub(crate) fn stop_counting() {
    let mut counting = COUNTING.lock().unwrap_or_else(PoisonError::into_inner);
    counting.sources_counting = counting.sources_counting.saturating_sub(1);
    if counting.sources_counting > 0 {
        return;
    }
    if let Some(ThreadThatCounts { id, thread }) = counting.thread_that_counts.take() {
        // SAFETY: the call takes the id of a thread and a message by value, and the thread named has a queue, made
        // when it made its window.
        if unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) }.is_ok() {
            let _ = thread.join();
        }
    }
}

pub(crate) fn is_counting() -> bool {
    IS_COUNTING.load(Ordering::Relaxed)
}

pub(crate) fn totals() -> InputTotals {
    InputTotals {
        keys: KEYS.load(Ordering::Relaxed),
        clicks: CLICKS.load(Ordering::Relaxed),
        scrolls: SCROLLS.load(Ordering::Relaxed),
    }
}

fn thread_that_counts() -> Option<ThreadThatCounts> {
    let (says_which_thread_counts, hears_which_thread_counts) = channel();
    let thread = std::thread::Builder::new()
        .name("sapiens-input-counts".to_string())
        .spawn(move || count_until_told_to_stop(&says_which_thread_counts))
        .ok()?;
    if let Ok(Some(id)) = hears_which_thread_counts.recv() {
        return Some(ThreadThatCounts { id, thread });
    }
    let _ = thread.join();
    None
}

fn count_until_told_to_stop(says_which_thread_counts: &Sender<Option<u32>>) {
    let program = this_program();
    let receiver = program.and_then(window_that_only_receives_messages);
    let is_registered = receiver.is_some_and(|receiver| registered(receiver, RIDEV_INPUTSINK));
    IS_COUNTING.store(is_registered, Ordering::Relaxed);
    if is_registered {
        // SAFETY: the call takes nothing and answers with the id of the thread that makes it.
        let _ = says_which_thread_counts.send(Some(unsafe { GetCurrentThreadId() }));
        hand_every_message_of_this_thread_to_its_window();
        IS_COUNTING.store(false, Ordering::Relaxed);
        registered(HWND::default(), RIDEV_REMOVE);
    } else {
        let _ = says_which_thread_counts.send(None);
    }
    forget_the_window(receiver, program);
}

fn registered(receiver: HWND, flags: RAWINPUTDEVICE_FLAGS) -> bool {
    let devices = [USAGE_OF_A_KEYBOARD, USAGE_OF_A_MOUSE].map(|usage| RAWINPUTDEVICE {
        usUsagePage: PAGE_OF_GENERIC_DESKTOP_DEVICES,
        usUsage: usage,
        dwFlags: flags,
        hwndTarget: receiver,
    });
    // SAFETY: the call is given the slice and the size of one of its records, and the window they name, if any, is
    // this thread's own.
    unsafe { RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32) }.is_ok()
}

fn hand_every_message_of_this_thread_to_its_window() {
    let mut message = MSG::default();
    // SAFETY: the message is written to, and then read from, a value that lives through both calls.
    while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {
        // SAFETY: as for the call that wrote the message.
        unsafe { DispatchMessageW(&raw const message) };
    }
}

fn this_program() -> Option<HINSTANCE> {
    // SAFETY: asked for no name, the call answers with the handle of this program, which lasts as long as it runs.
    unsafe { GetModuleHandleW(None) }.ok().map(HINSTANCE::from)
}

fn window_that_only_receives_messages(program: HINSTANCE) -> Option<HWND> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(count_one_message),
        hInstance: program,
        lpszClassName: NAME_OF_THE_WINDOW_CLASS,
        ..Default::default()
    };
    // SAFETY: the class and the name it points to live until the call returns, and `count_one_message`, which
    // it names, is part of this program for as long as it runs.
    if unsafe { RegisterClassW(&raw const class) } == 0 {
        return None;
    }
    // SAFETY: the class was registered just above under the name given here, which ends in a zero.
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            NAME_OF_THE_WINDOW_CLASS,
            NAME_OF_THE_WINDOW_CLASS,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(program),
            None,
        )
    }
    .ok()
}

fn forget_the_window(window: Option<HWND>, program: Option<HINSTANCE>) {
    if let Some(window) = window {
        // SAFETY: the window was made by this thread, which is the one that may destroy it.
        let _ = unsafe { DestroyWindow(window) };
    }
    // SAFETY: the name ends in a zero, and a class this program never registered, or still has a window of, is
    // left as it is.
    let _ = unsafe { UnregisterClassW(NAME_OF_THE_WINDOW_CLASS, program) };
}

unsafe extern "system" fn count_one_message(window: HWND, message: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if message == WM_INPUT {
        count(HRAWINPUT(l_param.0 as *mut c_void));
    }
    // SAFETY: the four values are the ones Windows gave this function, passed on unchanged.
    unsafe { DefWindowProcW(window, message, w_param, l_param) }
}

fn count(input: HRAWINPUT) {
    let mut event = RAWINPUT::default();
    let mut bytes = size_of::<RAWINPUT>() as u32;
    // SAFETY: the call is given the size of the event it writes to and of the header, and writes no further.
    let bytes_read = unsafe {
        GetRawInputData(
            input,
            RID_INPUT,
            Some(std::ptr::from_mut(&mut event).cast::<c_void>()),
            &raw mut bytes,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if bytes_read == BYTES_READ_WHEN_THE_READING_FAILED || bytes_read == 0 {
        return;
    }
    if event.header.dwType == RIM_TYPEKEYBOARD.0 {
        // SAFETY: the header says the event is of a keyboard, so that is the part Windows wrote.
        let (flags, virtual_key) = unsafe { (event.data.keyboard.Flags, event.data.keyboard.VKey) };
        let was_pressed = u32::from(flags) & RI_KEY_BREAK == 0;
        KEYS.fetch_add(u32::from(is_counted_as_a_key(virtual_key, was_pressed)), Ordering::Relaxed);
    } else if event.header.dwType == RIM_TYPEMOUSE.0 {
        // SAFETY: the header says the event is of a mouse, so that is the part Windows wrote.
        let buttons = u32::from(unsafe { event.data.mouse.Anonymous.Anonymous.usButtonFlags });
        CLICKS.fetch_add((buttons & BUTTONS_PRESSED).count_ones(), Ordering::Relaxed);
        SCROLLS.fetch_add(u32::from(buttons & WHEELS_TURNED != 0), Ordering::Relaxed);
    }
}
