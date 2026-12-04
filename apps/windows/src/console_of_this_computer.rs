// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{BufRead, ErrorKind, IsTerminal, Write};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::Duration;

use adapter_windows::ConsoleClosing;

use crate::host::Console;

const TIME_BETWEEN_LOOKS_AT_WHETHER_THE_CONSOLE_IS_CLOSING: Duration = Duration::from_millis(100);
const TIME_BEFORE_READING_A_CONSOLE_AGAIN_AFTER_ITS_END_OF_INPUT: Duration = Duration::from_millis(100);
const ENDS_OF_A_TYPED_LINE: [char; 2] = ['\r', '\n'];

#[derive(Debug)]
pub struct ConsoleOfThisComputer {
    lines_typed: Receiver<String>,
    can_be_typed_in: bool,
    closing: ConsoleClosing,
}

impl ConsoleOfThisComputer {
    pub fn open() -> Self {
        let (says_a_line_was_typed, lines_typed) = channel();
        let is_a_console = std::io::stdin().is_terminal();
        std::thread::spawn(move || read_what_is_typed(is_a_console, &says_a_line_was_typed));
        ConsoleOfThisComputer { lines_typed, can_be_typed_in: true, closing: ConsoleClosing::watch() }
    }

    pub fn let_it_close(&self) {
        let _ = std::io::stdout().flush();
        self.closing.let_it_close();
    }
}

fn read_what_is_typed(is_a_console: bool, says_a_line_was_typed: &Sender<String>) {
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) if is_a_console => std::thread::sleep(TIME_BEFORE_READING_A_CONSOLE_AGAIN_AFTER_ITS_END_OF_INPUT),
            Ok(0) => return,
            Ok(_) => {
                if says_a_line_was_typed.send(line.trim_end_matches(ENDS_OF_A_TYPED_LINE).to_string()).is_err() {
                    return;
                }
            }
            Err(error) if error.kind() == ErrorKind::InvalidData => {}
            Err(_) => return,
        }
    }
}

impl Console for ConsoleOfThisComputer {
    fn say(&mut self, words: &str) {
        println!("{words}");
    }

    fn ask(&mut self, question: &str) -> Option<String> {
        print!("{question}");
        let _ = std::io::stdout().flush();
        loop {
            match self.lines_typed.recv_timeout(TIME_BETWEEN_LOOKS_AT_WHETHER_THE_CONSOLE_IS_CLOSING) {
                Ok(line) => return Some(line),
                Err(RecvTimeoutError::Disconnected) => {
                    self.can_be_typed_in = false;
                    return None;
                }
                Err(RecvTimeoutError::Timeout) if self.closing.was_asked() => return None,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn lines_typed_since_it_last_answered(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        loop {
            match self.lines_typed.try_recv() {
                Ok(line) => lines.push(line),
                Err(TryRecvError::Empty) => return lines,
                Err(TryRecvError::Disconnected) => {
                    self.can_be_typed_in = false;
                    return lines;
                }
            }
        }
    }

    fn can_be_typed_in(&self) -> bool {
        self.can_be_typed_in
    }

    fn was_asked_to_close(&self) -> bool {
        self.closing.was_asked()
    }
}
