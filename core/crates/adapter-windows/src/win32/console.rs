// SPDX-License-Identifier: AGPL-3.0-only
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;
use std::time::{Duration, Instant};

use windows::core::{w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Console::{SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_C_EVENT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW, MSG, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_ENDSESSION, WM_QUERYENDSESSION, WNDCLASSW,
};

const TIME_BETWEEN_LOOKS_AT_WHETHER_IT_MAY_CLOSE: Duration = Duration::from_millis(20);
const LONGEST_TIME_THE_CLOSING_IS_HELD: Duration = Duration::from_secs(30);
const ANSWER_THAT_THE_SESSION_OF_WINDOWS_MAY_END: LRESULT = LRESULT(1);
const ANSWER_THAT_THE_MESSAGE_WAS_TAKEN: LRESULT = LRESULT(0);

static WAS_ASKED_TO_CLOSE: AtomicBool = AtomicBool::new(false);
static WAS_INTERRUPTED: AtomicBool = AtomicBool::new(false);
static MAY_CLOSE: AtomicBool = AtomicBool::new(false);

pub(crate) fn start_watching() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        // SAFETY: the function named is part of this program for as long as it runs, and takes and answers what
        // Windows asks of a handler of console control events.
        let _ = unsafe { SetConsoleCtrlHandler(Some(hold_the_console_until_it_may_close), true) };
        let _ = std::thread::Builder::new()
            .name("sapiens-end-of-the-windows-session".to_string())
            .spawn(hear_that_the_session_of_windows_ends);
    });
}

pub(crate) fn was_asked() -> bool {
    WAS_ASKED_TO_CLOSE.load(Ordering::Relaxed)
}

pub(crate) fn was_interrupted_since_it_was_last_asked() -> bool {
    WAS_INTERRUPTED.swap(false, Ordering::Relaxed)
}

pub(crate) fn let_it_close() {
    MAY_CLOSE.store(true, Ordering::Relaxed);
}

fn ask_and_wait_until_it_may_close() -> bool {
    WAS_ASKED_TO_CLOSE.store(true, Ordering::Relaxed);
    let asked_at = Instant::now();
    while !MAY_CLOSE.load(Ordering::Relaxed) {
        if asked_at.elapsed() >= LONGEST_TIME_THE_CLOSING_IS_HELD {
            return false;
        }
        std::thread::sleep(TIME_BETWEEN_LOOKS_AT_WHETHER_IT_MAY_CLOSE);
    }
    true
}

unsafe extern "system" fn hold_the_console_until_it_may_close(kind_of_event: u32) -> BOOL {
    if kind_of_event == CTRL_C_EVENT || kind_of_event == CTRL_BREAK_EVENT {
        WAS_INTERRUPTED.store(true, Ordering::Relaxed);
        return BOOL::from(true);
    }
    BOOL::from(ask_and_wait_until_it_may_close())
}

fn hear_that_the_session_of_windows_ends() {
    if window_that_is_never_shown().is_none() {
        return;
    }
    let mut message = MSG::default();
    // SAFETY: the message is written to, and then read from, a value that lives through both calls.
    while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {
        // SAFETY: as for the call that wrote the message.
        unsafe { DispatchMessageW(&raw const message) };
    }
}

fn window_that_is_never_shown() -> Option<HWND> {
    let class_name = w!("SapiensEndOfTheWindowsSession");
    // SAFETY: asked for no name, the call answers with the handle of this program, which lasts as long as it runs.
    let program = unsafe { GetModuleHandleW(None) }.ok()?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(answer_one_message),
        hInstance: program.into(),
        lpszClassName: class_name,
        ..Default::default()
    };
    // SAFETY: the class and the name it points to live until the call returns, and `answer_one_message`, which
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
            None,
            None,
            Some(program.into()),
            None,
        )
    }
    .ok()
}

unsafe extern "system" fn answer_one_message(window: HWND, message: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match message {
        WM_QUERYENDSESSION => ANSWER_THAT_THE_SESSION_OF_WINDOWS_MAY_END,
        WM_ENDSESSION if w_param.0 != 0 => {
            ask_and_wait_until_it_may_close();
            ANSWER_THAT_THE_MESSAGE_WAS_TAKEN
        }
        // SAFETY: the four values are the ones Windows gave this function, passed on unchanged.
        _ => unsafe { DefWindowProcW(window, message, w_param, l_param) },
    }
}
