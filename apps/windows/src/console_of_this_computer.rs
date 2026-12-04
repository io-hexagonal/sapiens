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
        std::thread::spawn(move || {
            read_what_is_typed(&mut std::io::stdin().lock(), is_a_console, &says_a_line_was_typed);
        });
        ConsoleOfThisComputer { lines_typed, can_be_typed_in: true, closing: ConsoleClosing::watch() }
    }

    pub fn let_it_close(&self) {
        let _ = std::io::stdout().flush();
        self.closing.let_it_close();
    }
}

fn read_what_is_typed(input: &mut impl BufRead, is_a_console: bool, says_a_line_was_typed: &Sender<String>) {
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

fn say_to(output: &mut impl Write, words: &str) {
    let _ = writeln!(output, "{words}");
}

fn ask_on(output: &mut impl Write, question: &str) {
    let _ = write!(output, "{question}").and_then(|()| output.flush());
}

impl Console for ConsoleOfThisComputer {
    fn say(&mut self, words: &str) {
        say_to(&mut std::io::stdout().lock(), words);
    }

    fn ask(&mut self, question: &str) -> Option<String> {
        ask_on(&mut std::io::stdout().lock(), question);
        let answer = loop {
            match self.lines_typed.recv_timeout(TIME_BETWEEN_LOOKS_AT_WHETHER_THE_CONSOLE_IS_CLOSING) {
                Ok(line) => break Some(line),
                Err(RecvTimeoutError::Disconnected) => {
                    self.can_be_typed_in = false;
                    break None;
                }
                Err(RecvTimeoutError::Timeout) if self.closing.was_asked() => break None,
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        let _ = self.closing.was_interrupted_since_it_was_last_asked();
        answer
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

    fn was_interrupted_since_it_last_answered(&mut self) -> bool {
        self.closing.was_interrupted_since_it_was_last_asked()
    }

    fn can_be_typed_in(&self) -> bool {
        self.can_be_typed_in
    }

    fn was_asked_to_close(&self) -> bool {
        self.closing.was_asked()
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use super::*;

    struct OutputThatFails;

    impl Write for OutputThatFails {
        fn write(&mut self, _words: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::from(ErrorKind::BrokenPipe))
        }
    }

    struct InputThatFailsOnceWith {
        failure: Option<ErrorKind>,
        then: Cursor<Vec<u8>>,
    }

    impl Read for InputThatFailsOnceWith {
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            match self.failure.take() {
                Some(kind) => Err(std::io::Error::from(kind)),
                None => self.then.read(into),
            }
        }
    }

    fn lines_read_from(input: impl Read, is_a_console: bool) -> Vec<String> {
        let (says_a_line_was_typed, lines_typed) = channel();
        read_what_is_typed(&mut std::io::BufReader::new(input), is_a_console, &says_a_line_was_typed);
        lines_typed.try_iter().collect()
    }

    #[test]
    fn a_write_that_fails_is_let_go_and_nothing_falls_over() {
        say_to(&mut OutputThatFails, "The session has ended.");
        ask_on(&mut OutputThatFails, "Type a folder: ");
    }

    #[test]
    fn what_is_typed_is_read_a_line_at_a_time_without_its_line_ending_until_the_input_ends() {
        let typed = Cursor::new(b"yes\r\n end \nlast".to_vec());
        assert_eq!(lines_read_from(typed, false), ["yes", " end ", "last"]);
    }

    #[test]
    fn a_line_that_is_not_text_is_skipped_and_reading_goes_on() {
        let typed =
            InputThatFailsOnceWith { failure: Some(ErrorKind::InvalidData), then: Cursor::new(b"end\n".to_vec()) };
        assert_eq!(lines_read_from(typed, false), ["end"]);
    }

    #[test]
    fn reading_ends_when_the_input_fails() {
        let typed =
            InputThatFailsOnceWith { failure: Some(ErrorKind::BrokenPipe), then: Cursor::new(b"end\n".to_vec()) };
        assert_eq!(lines_read_from(typed, false), Vec::<String>::new());
    }

    #[test]
    fn reading_ends_when_whoever_listened_has_gone() {
        let (says_a_line_was_typed, lines_typed) = channel();
        drop(lines_typed);
        read_what_is_typed(&mut Cursor::new(b"one\ntwo\n".to_vec()), true, &says_a_line_was_typed);
    }
}
