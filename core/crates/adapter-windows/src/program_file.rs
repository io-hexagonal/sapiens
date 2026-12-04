// SPDX-License-Identifier: AGPL-3.0-only
use std::fs::File;
use std::io::Read;

const MOST_BYTES_READ_FROM_THE_START_OF_A_PROGRAM: u64 = 4096;
const MARK_OF_AN_EXECUTABLE: &[u8] = b"MZ";
const WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN: usize = 0x3C;
const MARK_OF_THE_PE_HEADER: &[u8] = b"PE\0\0";
const BYTES_OF_THE_FILE_HEADER: usize = 20;
const WHERE_THE_OPTIONAL_HEADER_WRITES_THE_SUBSYSTEM: usize = 68;
const SUBSYSTEM_OF_A_CONSOLE_PROGRAM: u16 = 3;

pub(crate) fn is_a_console_program_at(path: &str) -> bool {
    let mut start = Vec::new();
    let was_read = File::open(path)
        .and_then(|file| file.take(MOST_BYTES_READ_FROM_THE_START_OF_A_PROGRAM).read_to_end(&mut start))
        .is_ok();
    was_read && subsystem_of(&start) == Some(SUBSYSTEM_OF_A_CONSOLE_PROGRAM)
}

fn subsystem_of(start_of_the_file: &[u8]) -> Option<u16> {
    if !start_of_the_file.starts_with(MARK_OF_AN_EXECUTABLE) {
        return None;
    }
    let pe_header = usize::try_from(u32_at(start_of_the_file, WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN)?).ok()?;
    if start_of_the_file.get(pe_header..pe_header.checked_add(MARK_OF_THE_PE_HEADER.len())?)? != MARK_OF_THE_PE_HEADER {
        return None;
    }
    let optional_header = pe_header.checked_add(MARK_OF_THE_PE_HEADER.len() + BYTES_OF_THE_FILE_HEADER)?;
    u16_at(start_of_the_file, optional_header.checked_add(WHERE_THE_OPTIONAL_HEADER_WRITES_THE_SUBSYSTEM)?)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let pair = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([pair[0], pair[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUBSYSTEM_OF_A_PROGRAM_WITH_WINDOWS: u16 = 2;
    const PLACE_OF_THE_PE_HEADER: usize = 0x80;

    fn start_of_a_program(subsystem: u16) -> Vec<u8> {
        let mut bytes = vec![0u8; 512];
        bytes[..2].copy_from_slice(MARK_OF_AN_EXECUTABLE);
        bytes[WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN..WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN + 4]
            .copy_from_slice(&(PLACE_OF_THE_PE_HEADER as u32).to_le_bytes());
        bytes[PLACE_OF_THE_PE_HEADER..PLACE_OF_THE_PE_HEADER + 4].copy_from_slice(MARK_OF_THE_PE_HEADER);
        let subsystem_at =
            PLACE_OF_THE_PE_HEADER + 4 + BYTES_OF_THE_FILE_HEADER + WHERE_THE_OPTIONAL_HEADER_WRITES_THE_SUBSYSTEM;
        bytes[subsystem_at..subsystem_at + 2].copy_from_slice(&subsystem.to_le_bytes());
        bytes
    }

    #[test]
    fn the_subsystem_is_read_from_the_optional_header_the_dos_header_points_to() {
        assert_eq!(subsystem_of(&start_of_a_program(SUBSYSTEM_OF_A_CONSOLE_PROGRAM)), Some(3));
        assert_eq!(subsystem_of(&start_of_a_program(SUBSYSTEM_OF_A_PROGRAM_WITH_WINDOWS)), Some(2));
    }

    #[test]
    fn a_file_that_is_not_a_program_or_is_cut_short_has_no_subsystem() {
        assert_eq!(subsystem_of(b""), None);
        assert_eq!(subsystem_of(b"#!/bin/sh\n"), None);

        let mut without_the_pe_mark = start_of_a_program(SUBSYSTEM_OF_A_CONSOLE_PROGRAM);
        without_the_pe_mark[PLACE_OF_THE_PE_HEADER] = b'X';
        assert_eq!(subsystem_of(&without_the_pe_mark), None);

        let cut_short = start_of_a_program(SUBSYSTEM_OF_A_CONSOLE_PROGRAM);
        assert_eq!(subsystem_of(&cut_short[..PLACE_OF_THE_PE_HEADER + 30]), None);

        let mut pointing_beyond_the_end = start_of_a_program(SUBSYSTEM_OF_A_CONSOLE_PROGRAM);
        pointing_beyond_the_end
            [WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN..WHERE_THE_PLACE_OF_THE_PE_HEADER_IS_WRITTEN + 4]
            .copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(subsystem_of(&pointing_beyond_the_end), None);
    }

    #[test]
    fn a_program_is_a_console_program_only_when_its_file_says_so() {
        let folder = std::env::temp_dir().join(format!("sapiens-program-file-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let console = folder.join("shell.exe");
        let with_windows = folder.join("editor.exe");
        std::fs::write(&console, start_of_a_program(SUBSYSTEM_OF_A_CONSOLE_PROGRAM)).unwrap();
        std::fs::write(&with_windows, start_of_a_program(SUBSYSTEM_OF_A_PROGRAM_WITH_WINDOWS)).unwrap();

        assert!(is_a_console_program_at(console.to_str().unwrap()));
        assert!(!is_a_console_program_at(with_windows.to_str().unwrap()));
        assert!(!is_a_console_program_at(folder.join("gone.exe").to_str().unwrap()), "a file that cannot be read");

        std::fs::remove_dir_all(&folder).unwrap();
    }
}
