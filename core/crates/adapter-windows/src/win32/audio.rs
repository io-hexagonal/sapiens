// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::Cell;

use sapiens_ports::driven::AudioActivity;
use windows::core::Interface;
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::{
    eCapture, eRender, AudioSessionStateActive, EDataFlow, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

use super::processes;

pub(crate) fn activity() -> AudioActivity {
    prepare_this_thread_for_the_audio_service();
    AudioActivity {
        using_microphone: apps_with_an_active_session(eCapture),
        microphone_devices: Vec::new(),
        playing: apps_with_an_active_session(eRender),
    }
}

fn prepare_this_thread_for_the_audio_service() {
    thread_local! {
        static IS_PREPARED: Cell<bool> = const { Cell::new(false) };
    }
    IS_PREPARED.with(|is_prepared| {
        if !is_prepared.get() {
            // SAFETY: the call takes two values and prepares the thread it runs on, which this program never undoes.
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
    let mut pids = Vec::new();
    for device in active_devices(direction)? {
        for session in sessions_of(&device) {
            pids.extend(pid_of_the_app_heard_in(&session));
        }
    }
    Ok(pids)
}

fn active_devices(direction: EDataFlow) -> windows::core::Result<Vec<IMMDevice>> {
    // SAFETY: every call is a method of an object this function holds, which stays alive while it is held, and each
    // device is asked for by a number below the count its list gave.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = devices.EnumAudioEndpoints(direction, DEVICE_STATE_ACTIVE)?;
        (0..devices.GetCount()?).map(|device| devices.Item(device)).collect()
    }
}

fn sessions_of(device: &IMMDevice) -> Vec<IAudioSessionControl> {
    // SAFETY: every call is a method of an object borrowed or held here, which stays alive meanwhile, and each
    // session is asked for by a number below the count its list gave.
    unsafe {
        let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { return Vec::new() };
        let Ok(sessions) = manager.GetSessionEnumerator() else { return Vec::new() };
        (0..sessions.GetCount().unwrap_or(0)).filter_map(|session| sessions.GetSession(session).ok()).collect()
    }
}

fn pid_of_the_app_heard_in(session: &IAudioSessionControl) -> Option<u32> {
    // SAFETY: the session is borrowed, so it is alive for the call.
    let is_active = unsafe { session.GetState() }.is_ok_and(|state| state == AudioSessionStateActive);
    let session = session.cast::<IAudioSessionControl2>().ok()?;
    // SAFETY: both calls are methods of the session held here.
    let (is_of_the_system, pid) = unsafe { (session.IsSystemSoundsSession() == S_OK, session.GetProcessId()) };
    let pid = pid.ok()?;
    (is_active && !is_of_the_system && pid != 0).then_some(pid)
}
