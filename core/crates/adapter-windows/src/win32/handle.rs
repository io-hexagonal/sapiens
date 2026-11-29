// SPDX-License-Identifier: AGPL-3.0-only
use windows::Win32::Foundation::{CloseHandle, HANDLE};

#[derive(Debug)]
pub(super) struct OwnedHandle(pub HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
