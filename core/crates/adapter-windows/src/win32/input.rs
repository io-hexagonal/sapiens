// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Once;

use sapiens_ports::driven::InputTotals;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK,
    RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW, HWND_MESSAGE, MSG, RI_KEY_BREAK,
    RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_HWHEEL, RI_MOUSE_LEFT_BUTTON_DOWN,
    RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_WHEEL, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT,
    WNDCLASSW,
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

static KEYS: AtomicU32 = AtomicU32::new(0);
static CLICKS: AtomicU32 = AtomicU32::new(0);
static SCROLLS: AtomicU32 = AtomicU32::new(0);
static IS_COUNTING: AtomicBool = AtomicBool::new(false);

pub(crate) fn start_counting() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let (says_it_has_tried_to_start, hears_it_has_tried_to_start) = channel();
        let was_started = std::thread::Builder::new()
            .name("sapiens-input-counts".to_string())
            .spawn(move || count_until_the_program_ends(&says_it_has_tried_to_start))
            .is_ok();
        if was_started {
            let _ = hears_it_has_tried_to_start.recv();
        }
    });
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

fn count_until_the_program_ends(says_it_has_tried_to_start: &Sender<()>) {
    let is_registered = window_that_only_receives_messages().is_some_and(is_sent_the_input_of_every_app);
    IS_COUNTING.store(is_registered, Ordering::Relaxed);
    let _ = says_it_has_tried_to_start.send(());
    if is_registered {
        hand_every_message_of_this_thread_to_its_window();
        IS_COUNTING.store(false, Ordering::Relaxed);
    }
}

fn is_sent_the_input_of_every_app(receiver: HWND) -> bool {
    let devices = [USAGE_OF_A_KEYBOARD, USAGE_OF_A_MOUSE].map(|usage| RAWINPUTDEVICE {
        usUsagePage: PAGE_OF_GENERIC_DESKTOP_DEVICES,
        usUsage: usage,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: receiver,
    });
    // SAFETY: the call is given the slice and the size of one of its records, and the window they name is this
    // thread's own.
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

fn window_that_only_receives_messages() -> Option<HWND> {
    let class_name = w!("SapiensInputCounts");
    // SAFETY: asked for no name, the call answers with the handle of this program, which lasts as long as it runs.
    let program = unsafe { GetModuleHandleW(None) }.ok()?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(count_one_message),
        hInstance: program.into(),
        lpszClassName: class_name,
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
            class_name,
            class_name,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(program.into()),
            None,
        )
    }
    .ok()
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
