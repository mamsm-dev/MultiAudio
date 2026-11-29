// No console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accent;
#[cfg(any(windows, test))]
mod buffer;
#[cfg(not(windows))]
mod linux;
mod types;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
use linux::Backend;
#[cfg(windows)]
use windows::Backend;

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use tauri::{Manager, RunEvent, State};
use types::{Level, Listing};

// One lock for all audio calls, so a refresh never sees a half-built route.
type Audio = Mutex<Backend>;

fn lock<'a>(audio: &'a State<'_, Audio>) -> MutexGuard<'a, Backend> {
    audio.lock().unwrap_or_else(|e| e.into_inner())
}

const REPO_URL: &str = "https://github.com/mamsm-dev/MultiAudio";
const RELEASES_URL: &str = "https://github.com/mamsm-dev/MultiAudio/releases/latest";

#[tauri::command]
fn platform() -> &'static str {
    if cfg!(windows) { "win32" } else { "linux" }
}

#[tauri::command]
fn version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command(async)]
fn accent() -> Option<String> {
    accent::read()
}

/// Only these two fixed addresses can be opened.
#[tauri::command(async)]
fn open_page(page: String) -> Result<(), String> {
    open::that(if page == "releases" { RELEASES_URL } else { REPO_URL }).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn list(audio: State<'_, Audio>, rescan: bool) -> Result<Listing, String> {
    #[cfg(windows)]
    return lock(&audio).list(rescan);
    #[cfg(not(windows))]
    {
        let _ = rescan;
        lock(&audio).list()
    }
}

#[tauri::command(async)]
fn start(audio: State<'_, Audio>, ids: Vec<String>, delays: HashMap<String, f32>, levels: HashMap<String, Level>) -> Result<(), String> {
    #[cfg(windows)]
    return lock(&audio).start(&ids, &delays, &levels);
    #[cfg(not(windows))]
    {
        // On Linux the system keeps each device's volume itself.
        let _ = levels.values().map(|l| (l.volume, l.muted));
        lock(&audio).start(&ids, &delays)
    }
}

#[tauri::command(async)]
fn stop(audio: State<'_, Audio>) -> Result<(), String> {
    lock(&audio).stop()
}

#[tauri::command(async)]
fn volume(audio: State<'_, Audio>, id: String, value: u32) -> Result<(), String> {
    lock(&audio).volume(&id, value)
}

#[tauri::command(async)]
fn mute(audio: State<'_, Audio>, id: String, muted: bool) -> Result<(), String> {
    lock(&audio).mute(&id, muted)
}

/// Live delay change. Linux rebuilds the route through `start` instead.
#[tauri::command(async)]
fn delay(audio: State<'_, Audio>, id: String, seconds: f32) {
    #[cfg(windows)]
    lock(&audio).delay(&id, seconds);
    #[cfg(not(windows))]
    let _ = (audio, id, seconds);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(Audio::default())
        .invoke_handler(tauri::generate_handler![platform, version, accent, open_page, list, start, stop, volume, mute, delay])
        .setup(|app| {
            // Remove a route left behind by a crash.
            let _ = lock(&app.state::<Audio>()).stop();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start MultiAudio")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                let _ = lock(&app.state::<Audio>()).stop();
            }
        });
}
