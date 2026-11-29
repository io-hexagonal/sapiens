// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::Cell;

use sapiens_ports::driven::AudioActivity;
use windows::core::Interface;
use windows::Win32::Media::Audio::{
    eCapture, eRender, AudioSessionStateActive, EDataFlow, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

use super::processes;

pub(crate) fn activity() -> AudioActivity {
    prepare_this_thread_for_the_audio_service();
    AudioActivity {
        using_microphone: apps_with_an_active_session(eCapture),
        playing: apps_with_an_active_session(eRender),
    }
}

fn prepare_this_thread_for_the_audio_service() {
    thread_local! {
        static IS_PREPARED: Cell<bool> = const { Cell::new(false) };
    }
    IS_PREPARED.with(|is_prepared| {
        if !is_prepared.get() {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            is_prepared.set(true);
        }
    });
}

fn apps_with_an_active_session(direction: EDataFlow) -> Vec<String> {
    let mut apps = pids_with_an_active_session(direction)
        .unwrap_or_default()
        .into_iter()
        .filter_map(processes::app_of)
        .collect::<Vec<String>>();
    apps.sort();
    apps.dedup();
    apps
}

fn pids_with_an_active_session(direction: EDataFlow) -> windows::core::Result<Vec<u32>> {
    let devices: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
    let devices = unsafe { devices.EnumAudioEndpoints(direction, DEVICE_STATE_ACTIVE) }?;
    let mut pids = Vec::new();
    for device in 0..unsafe { devices.GetCount() }? {
        let device = unsafe { devices.Item(device) }?;
        let Ok(manager) = (unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) }) else { continue };
        let Ok(sessions) = (unsafe { manager.GetSessionEnumerator() }) else { continue };
        for session in 0..unsafe { sessions.GetCount() }.unwrap_or(0) {
            let Ok(session) = (unsafe { sessions.GetSession(session) }) else { continue };
            let is_active = unsafe { session.GetState() }.is_ok_and(|state| state == AudioSessionStateActive);
            let Ok(session) = session.cast::<IAudioSessionControl2>() else { continue };
            let is_of_the_system = unsafe { session.IsSystemSoundsSession() }.0 == 0;
            let Ok(pid) = (unsafe { session.GetProcessId() }) else { continue };
            if is_active && !is_of_the_system && pid != 0 {
                pids.push(pid);
            }
        }
    }
    Ok(pids)
}
