//! Windows per-program volume through WASAPI audio sessions.
//! Choosing a program's output has no public API, so the UI links to Windows settings for that.
use crate::types::AppStream;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{CloseHandle, BOOL, S_OK};
use windows::Win32::Media::Audio::{
    eRender, AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = [0u16; 520];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        result.ok()?;
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        Some(std::path::Path::new(&path).file_stem()?.to_string_lossy().into_owned())
    }
}

/// Every live session of other programs, on all active outputs.
fn sessions() -> windows::core::Result<Vec<(u32, ISimpleAudioVolume)>> {
    let mut found = Vec::new();
    unsafe {
        // Fails harmlessly if this thread already initialised COM.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for d in 0..devices.GetCount()? {
            let manager: IAudioSessionManager2 = devices.Item(d)?.Activate(CLSCTX_ALL, None)?;
            let list = manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                let control: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
                if control.GetState()? == AudioSessionStateExpired || control.IsSystemSoundsSession() == S_OK {
                    continue;
                }
                let Ok(pid) = control.GetProcessId() else { continue };
                if pid != 0 && pid != std::process::id() {
                    found.push((pid, control.cast()?));
                }
            }
        }
    }
    Ok(found)
}

pub fn apps() -> Result<Vec<AppStream>, String> {
    let mut apps: Vec<AppStream> = Vec::new();
    for (pid, volume) in sessions().map_err(|e| e.to_string())? {
        let id = pid.to_string();
        if apps.iter().any(|a| a.id == id) {
            continue;
        }
        let Some(name) = process_name(pid) else { continue };
        let level = unsafe { volume.GetMasterVolume() }.map_err(|e| e.to_string())?;
        let muted = unsafe { volume.GetMute() }.map_err(|e| e.to_string())?;
        apps.push(AppStream {
            id,
            name,
            detail: String::new(),
            volume: (level * 100.0).round() as u32,
            muted: muted.as_bool(),
            output: None,
        });
    }
    Ok(apps)
}

fn each(id: &str, apply: impl Fn(&ISimpleAudioVolume) -> windows::core::Result<()>) -> Result<(), String> {
    for (pid, volume) in sessions().map_err(|e| e.to_string())? {
        if pid.to_string() == id {
            apply(&volume).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn set_volume(id: &str, percent: u32) -> Result<(), String> {
    each(id, |v| unsafe { v.SetMasterVolume(percent.min(100) as f32 / 100.0, std::ptr::null()) })
}

pub fn set_mute(id: &str, muted: bool) -> Result<(), String> {
    each(id, |v| unsafe { v.SetMute(BOOL::from(muted), std::ptr::null()) })
}
