//! Windows backend: captures the default output (WASAPI loopback) and replays it
//! on every other selected device, each with its own volume and delay.
use crate::buffer::DelayBuffer;
use crate::types::{Device, Level, Listing, MAX_DELAY};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

const BASE_MS: u32 = 40;
const SLACK_MS: u32 = 100;

struct Output {
    buffer: DelayBuffer,
    volume: u32,
    muted: bool,
    rate: u32,
}

type Shared = Arc<Mutex<Output>>;

fn frames(rate: u32, seconds: f32) -> usize {
    ((seconds.clamp(0.0, MAX_DELAY) + BASE_MS as f32 / 1000.0) * rate as f32) as usize
}

struct Engine {
    outputs: HashMap<String, Shared>,
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

#[derive(Default)]
pub struct Backend {
    engine: Option<Engine>,
    bluetooth: Option<Vec<String>>,
}

fn bluetooth_names() -> Vec<String> {
    const SCRIPT: &str = "[Console]::OutputEncoding = [Text.Encoding]::UTF8
Get-PnpDevice -PresentOnly | Where-Object { $_.InstanceId -like 'BTHENUM*' -or $_.InstanceId -like 'BTHLE*' } |
Select-Object -ExpandProperty FriendlyName";
    Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
        .unwrap_or_default()
}

fn default_name() -> Option<String> {
    cpal::default_host().default_output_device()?.name().ok()
}

fn find(name: &str) -> Option<cpal::Device> {
    cpal::default_host().output_devices().ok()?.find(|d| d.name().map(|n| n == name).unwrap_or(false))
}

fn float_config(device: &cpal::Device) -> Result<cpal::StreamConfig, String> {
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    if config.sample_format() != cpal::SampleFormat::F32 {
        return Err("UNSUPPORTED_FORMAT".into());
    }
    Ok(config.config())
}

/// Builds all streams. They are not Send, so this runs on the engine thread.
fn open_streams(source_name: &str, outputs: &HashMap<String, Shared>, failed: &Arc<AtomicBool>) -> Result<Vec<cpal::Stream>, String> {
    let source = find(source_name).ok_or("NO_AUDIO")?;
    let source_config = float_config(&source)?;
    let source_rate = source_config.sample_rate.0;
    let source_channels = source_config.channels as usize;
    let mut streams = Vec::new();

    for (name, shared) in outputs {
        let device = find(name).ok_or("NEED_TWO")?;
        let config = float_config(&device)?;
        let channels = config.channels as usize;
        let (state, flag) = (shared.clone(), failed.clone());
        let stream = device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let Ok(mut out) = state.lock() else { return };
                    let gain = if out.muted { 0.0 } else { out.volume as f32 / 100.0 };
                    for frame in data.chunks_mut(channels) {
                        let [l, r] = out.buffer.pop().unwrap_or([0.0; 2]);
                        for (i, sample) in frame.iter_mut().enumerate() {
                            *sample = match i {
                                0 if channels == 1 => (l + r) * 0.5 * gain,
                                0 => l * gain,
                                1 => r * gain,
                                _ => 0.0,
                            };
                        }
                    }
                },
                move |_| flag.store(true, Ordering::Relaxed),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        streams.push(stream);
    }

    // Linear resampling from the source rate to each output rate.
    let targets: Vec<Shared> = outputs.values().cloned().collect();
    let mut positions = vec![0.0f64; targets.len()];
    let mut last = [0.0f32; 2];
    let flag = failed.clone();
    let capture = source
        .build_input_stream(
            &source_config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                for (target, position) in targets.iter().zip(positions.iter_mut()) {
                    let Ok(mut out) = target.lock() else { continue };
                    let step = source_rate as f64 / out.rate as f64;
                    let mut previous = last;
                    for frame in data.chunks(source_channels) {
                        let current = [frame[0], *frame.get(1).unwrap_or(&frame[0])];
                        while *position < 1.0 {
                            let t = *position as f32;
                            out.buffer.push([
                                previous[0] + (current[0] - previous[0]) * t,
                                previous[1] + (current[1] - previous[1]) * t,
                            ]);
                            *position += step;
                        }
                        *position -= 1.0;
                        previous = current;
                    }
                }
                if let Some(frame) = data.chunks(source_channels).last() {
                    last = [frame[0], *frame.get(1).unwrap_or(&frame[0])];
                }
            },
            move |_| flag.store(true, Ordering::Relaxed),
            None,
        )
        .map_err(|e| e.to_string())?;
    capture.play().map_err(|e| e.to_string())?;
    streams.push(capture);
    Ok(streams)
}

impl Backend {
    pub fn list(&mut self, rescan: bool) -> Result<Listing, String> {
        // Stops if a device failed or the default output changed (which could cause feedback).
        if self.engine.as_ref().is_some_and(|e| e.thread.is_finished()) {
            self.engine = None;
        }
        if rescan || self.bluetooth.is_none() {
            self.bluetooth = Some(bluetooth_names());
        }
        let known = self.bluetooth.as_deref().unwrap_or_default();
        let default = default_name();
        let devices = cpal::default_host()
            .output_devices()
            .map_err(|e| e.to_string())?
            .filter_map(|d| d.name().ok())
            .map(|name| Device {
                bluetooth: name.to_lowercase().contains("bluetooth") || known.iter().any(|k| name.contains(k.as_str())),
                is_default: Some(&name) == default.as_ref(),
                volume: 100,
                muted: false,
                id: name.clone(),
                name,
            })
            .collect();
        Ok(Listing { devices, active: self.engine.is_some() })
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if let Some(engine) = self.engine.take() {
            let _ = engine.stop.send(());
            let _ = engine.thread.join();
        }
        Ok(())
    }

    pub fn start(&mut self, ids: &[String], delays: &HashMap<String, f32>, levels: &HashMap<String, Level>) -> Result<(), String> {
        self.stop()?;
        let source = default_name().ok_or("NO_AUDIO")?;
        let mut outputs = HashMap::new();
        for id in ids.iter().filter(|id| **id != source) {
            let device = find(id).ok_or("NEED_TWO")?;
            let rate = float_config(&device)?.sample_rate.0;
            let level = levels.get(id).copied().unwrap_or(Level { volume: 100, muted: false });
            let target = frames(rate, delays.get(id).copied().unwrap_or(0.0));
            let slack = (rate * SLACK_MS / 1000) as usize;
            let output = Output { buffer: DelayBuffer::new(target, slack), volume: level.volume, muted: level.muted, rate };
            outputs.insert(id.clone(), Arc::new(Mutex::new(output)));
        }
        if outputs.is_empty() {
            return Err("NO_TARGET".into());
        }

        let (stop, stopped) = channel();
        let (ready, started) = channel();
        let streams_for = outputs.clone();
        let thread = std::thread::spawn(move || {
            let failed = Arc::new(AtomicBool::new(false));
            let streams = match open_streams(&source, &streams_for, &failed) {
                Ok(streams) => streams,
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            let _ = ready.send(Ok(()));
            while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(Duration::from_secs(1)) {
                if failed.load(Ordering::Relaxed) || default_name().as_ref() != Some(&source) {
                    break;
                }
            }
            drop(streams);
        });
        started.recv().map_err(|e| e.to_string())??;
        self.engine = Some(Engine { outputs, stop, thread });
        Ok(())
    }

    fn change(&mut self, id: &str, apply: impl FnOnce(&mut Output)) {
        if let Some(shared) = self.engine.as_ref().and_then(|e| e.outputs.get(id)) {
            if let Ok(mut output) = shared.lock() {
                apply(&mut output);
            }
        }
    }

    pub fn volume(&mut self, id: &str, percent: u32) -> Result<(), String> {
        self.change(id, |o| o.volume = percent.min(100));
        Ok(())
    }

    pub fn mute(&mut self, id: &str, muted: bool) -> Result<(), String> {
        self.change(id, |o| o.muted = muted);
        Ok(())
    }

    pub fn delay(&mut self, id: &str, seconds: f32) {
        self.change(id, |o| {
            let target = frames(o.rate, seconds);
            o.buffer.set_target(target);
        });
    }
}
