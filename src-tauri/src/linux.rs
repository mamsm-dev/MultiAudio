//! Linux backend: drives PulseAudio / PipeWire (pipewire-pulse) through pactl.
use crate::types::{AppStream, Device, Listing, MAX_DELAY};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::process::{Command, Stdio};

const SINK: &str = "multiaudio";

type Run = Box<dyn FnMut(&[&str]) -> Result<String, String> + Send>;
type Kill = Box<dyn FnOnce() + Send>;
type Loopback = Box<dyn FnMut(&[String]) -> Result<Kill, String> + Send>;

fn pactl(args: &[&str]) -> Result<String, String> {
    // C.UTF-8 keeps device names intact; LC_ALL also forces "." decimals in JSON.
    let out = Command::new("pactl").args(args).env("LC_ALL", "C.UTF-8").output().map_err(|e| {
        if e.kind() == ErrorKind::NotFound { "PACTL_MISSING".into() } else { e.to_string() }
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn pw_loopback(args: &[String]) -> Result<Kill, String> {
    let mut child = Command::new("pw-loopback")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| if e.kind() == ErrorKind::NotFound { "DELAY_UNSUPPORTED".into() } else { e.to_string() })?;
    Ok(Box::new(move || {
        let _ = child.kill();
        let _ = child.wait();
    }))
}

/// One delayed copy of our sink's audio per device. dont-reconnect stops a loopback from
/// falling back to the default output (our own sink) when its device disappears.
fn loopback_args(device: &str, seconds: f32) -> Vec<String> {
    [
        "--name", "multiaudio-loop", "--delay", &seconds.to_string(),
        "--capture", SINK, "--capture-props", "{ stream.capture.sink = true node.dont-reconnect = true }",
        "--playback", device, "--playback-props", "{ node.dont-reconnect = true }",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Modules we loaded, from "pactl list short modules": id <tab> name <tab> arguments.
fn our_modules(text: &str) -> Vec<String> {
    let ours = format!("sink_name={SINK}");
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (id, name, args) = (parts.next()?, parts.next()?, parts.next()?);
            let kind = name == "module-combine-sink" || name == "module-null-sink";
            (kind && args.split_whitespace().any(|a| a == ours)).then(|| id.to_string())
        })
        .collect()
}

fn percent_of(item: &Value) -> u32 {
    item["volume"]
        .as_object()
        .and_then(|channels| channels.values().next())
        .and_then(|c| c["value_percent"].as_str())
        .and_then(|p| p.trim().trim_end_matches('%').parse().ok())
        .unwrap_or(100)
}

/// A program's stream. Streams without an application name, and our own routing, are skipped.
fn app_from(input: &Value, sinks: &[Value]) -> Option<AppStream> {
    let props = &input["properties"];
    let name = props["application.name"].as_str().or_else(|| props["application.process.binary"].as_str())?;
    let ours = ["node.name", "media.name"]
        .iter()
        .any(|key| props[*key].as_str().is_some_and(|v| v.contains("multiaudio-loop") || v.contains("output.multiaudio")));
    if ours || name == "pw-loopback" {
        return None;
    }
    let output = sinks.iter().find(|s| s["index"] == input["sink"]).and_then(|s| s["name"].as_str());
    Some(AppStream {
        id: input["index"].as_u64()?.to_string(),
        name: name.to_string(),
        detail: props["media.name"].as_str().unwrap_or_default().to_string(),
        volume: percent_of(input),
        muted: input["mute"].as_bool().unwrap_or(false),
        output: output.map(String::from),
    })
}

fn device_from(sink: &Value) -> Option<Device> {
    let name = sink["name"].as_str()?;
    let volume = percent_of(sink);
    Some(Device {
        id: name.to_string(),
        name: sink["description"].as_str().unwrap_or(name).to_string(),
        bluetooth: name.starts_with("bluez_output.")
            || name.starts_with("bluez_sink.")
            || sink["properties"]["device.bus"] == "bluetooth",
        volume,
        muted: sink["mute"].as_bool().unwrap_or(false),
        is_default: false,
    })
}

pub struct Backend {
    run: Run,
    loopback: Loopback,
    previous: Option<String>,
    loops: Vec<Kill>,
}

impl Default for Backend {
    fn default() -> Self {
        Self::new(Box::new(pactl), Box::new(pw_loopback))
    }
}

impl Backend {
    fn new(run: Run, loopback: Loopback) -> Self {
        Self { run, loopback, previous: None, loops: Vec::new() }
    }

    fn json(&mut self, what: &str) -> Result<Vec<Value>, String> {
        let text = (self.run)(&["--format=json", "list", what])?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    fn modules(&mut self) -> Result<Vec<String>, String> {
        Ok(our_modules(&(self.run)(&["list", "short", "modules"])?))
    }

    fn devices(&mut self) -> Result<Vec<Device>, String> {
        Ok(self.json("sinks")?.iter().filter_map(device_from).filter(|d| d.id != SINK).collect())
    }

    pub fn list(&mut self) -> Result<Listing, String> {
        Ok(Listing { devices: self.devices()?, active: !self.modules()?.is_empty() })
    }

    // A stream may end between listing and moving, so failures are ignored.
    fn move_all(&mut self, streams: &[u64], sink: &str) {
        for id in streams {
            let _ = (self.run)(&["move-sink-input", &id.to_string(), sink]);
        }
    }

    pub fn stop(&mut self) -> Result<(), String> {
        for kill in self.loops.drain(..) {
            kill();
        }
        let modules = self.modules()?;
        if modules.is_empty() {
            return Ok(());
        }
        let devices = self.devices()?;
        let previous = self.previous.take();
        let fallback = devices.iter().find(|d| Some(&d.id) == previous.as_ref()).or(devices.first());
        if let Some(fallback) = fallback.map(|d| d.id.clone()) {
            let ours = self.json("sinks")?.iter().find(|s| s["name"] == SINK).and_then(|s| s["index"].as_u64());
            let playing: Vec<u64> = self
                .json("sink-inputs")?
                .iter()
                .filter(|i| ours.is_some() && i["sink"].as_u64() == ours)
                .filter_map(|i| i["index"].as_u64())
                .collect();
            (self.run)(&["set-default-sink", &fallback])?;
            self.move_all(&playing, &fallback);
        }
        for id in modules {
            (self.run)(&["unload-module", &id])?;
        }
        Ok(())
    }

    /// Without any delay the simpler combined sink is used.
    pub fn start(&mut self, selected: &[String], delays: &HashMap<String, f32>) -> Result<(), String> {
        let known: HashSet<String> = self.devices()?.into_iter().map(|d| d.id).collect();
        let mut seen = HashSet::new();
        let targets: Vec<String> = selected
            .iter()
            .filter(|id| known.contains(*id) && !id.contains([',', ' ']) && seen.insert((*id).clone()))
            .cloned()
            .collect();
        if targets.len() < 2 {
            return Err("NEED_TWO".into());
        }

        self.stop()?;
        let current = (self.run)(&["get-default-sink"])?.trim().to_string();
        self.previous = (current != SINK).then_some(current);
        // Collected before loading, so the module's own streams are never moved.
        let playing: Vec<u64> = self.json("sink-inputs")?.iter().filter_map(|i| i["index"].as_u64()).collect();

        let seconds = |id: &String| delays.get(id).copied().unwrap_or(0.0).clamp(0.0, MAX_DELAY);
        let delayed = targets.iter().any(|id| seconds(id) > 0.0);
        let name = format!("sink_name={SINK}");
        let description = "sink_properties=device.description=MultiAudio";
        if delayed {
            (self.run)(&["load-module", "module-null-sink", &name, description])?;
        } else {
            let slaves = format!("slaves={}", targets.join(","));
            (self.run)(&["load-module", "module-combine-sink", &name, &slaves, description])?;
        }

        let routed = (|| {
            if delayed {
                for id in &targets {
                    let kill = (self.loopback)(&loopback_args(id, seconds(id)))?;
                    self.loops.push(kill);
                }
            }
            (self.run)(&["set-default-sink", SINK]).map(|_| ())
        })();
        if let Err(error) = routed {
            let _ = self.stop();
            return Err(error);
        }
        self.move_all(&playing, SINK);
        Ok(())
    }

    fn known(&mut self, id: &str) -> Result<bool, String> {
        Ok(self.devices()?.iter().any(|d| d.id == id))
    }

    pub fn volume(&mut self, id: &str, percent: u32) -> Result<(), String> {
        if self.known(id)? {
            (self.run)(&["set-sink-volume", id, &format!("{}%", percent.min(100))])?;
        }
        Ok(())
    }

    pub fn mute(&mut self, id: &str, muted: bool) -> Result<(), String> {
        if self.known(id)? {
            (self.run)(&["set-sink-mute", id, if muted { "1" } else { "0" }])?;
        }
        Ok(())
    }
}

impl Backend {
    pub fn apps(&mut self) -> Result<Vec<AppStream>, String> {
        let sinks = self.json("sinks")?;
        Ok(self.json("sink-inputs")?.iter().filter_map(|i| app_from(i, &sinks)).collect())
    }

    fn is_app(&mut self, id: &str) -> Result<bool, String> {
        Ok(self.apps()?.iter().any(|a| a.id == id))
    }

    pub fn app_volume(&mut self, id: &str, percent: u32) -> Result<(), String> {
        if self.is_app(id)? {
            (self.run)(&["set-sink-input-volume", id, &format!("{}%", percent.min(100))])?;
        }
        Ok(())
    }

    pub fn app_mute(&mut self, id: &str, muted: bool) -> Result<(), String> {
        if self.is_app(id)? {
            (self.run)(&["set-sink-input-mute", id, if muted { "1" } else { "0" }])?;
        }
        Ok(())
    }

    pub fn app_output(&mut self, id: &str, output: &str) -> Result<(), String> {
        let exists = self.json("sinks")?.iter().any(|s| s["name"] == output);
        if exists && self.is_app(id)? {
            (self.run)(&["move-sink-input", id, output])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Fake {
        default: String,
        loaded: bool,
        calls: Vec<String>,
        running: usize,
    }

    fn fake(loopback_works: bool) -> (Backend, Arc<Mutex<Fake>>) {
        let state = Arc::new(Mutex::new(Fake { default: "speakers".into(), ..Default::default() }));
        let (a, b) = (state.clone(), state.clone());
        let run: Run = Box::new(move |args| {
            let mut f = a.lock().unwrap();
            f.calls.push(args.join(" "));
            Ok(match args[0] {
                "--format=json" if args[2] == "sinks" => r#"[{"index":1,"name":"speakers"},
                    {"index":2,"name":"bluez_output.A"},{"index":3,"name":"bluez_output.B"}]"#.into(),
                "--format=json" => "[]".into(),
                "list" if f.loaded => "42\tmodule-null-sink\tsink_name=multiaudio\n".into(),
                "get-default-sink" => format!("{}\n", f.default),
                "set-default-sink" => { f.default = args[1].into(); String::new() }
                "load-module" => { f.loaded = true; String::new() }
                "unload-module" => { f.loaded = false; String::new() }
                _ => String::new(),
            })
        });
        let loopback: Loopback = Box::new(move |_| {
            if !loopback_works {
                return Err("DELAY_UNSUPPORTED".into());
            }
            b.lock().unwrap().running += 1;
            let c = b.clone();
            Ok(Box::new(move || c.lock().unwrap().running -= 1) as Kill)
        });
        (Backend::new(run, loopback), state)
    }

    fn two() -> Vec<String> {
        vec!["bluez_output.A".into(), "bluez_output.B".into()]
    }

    #[test]
    fn combines_and_restores() {
        let (mut backend, state) = fake(true);
        backend.start(&two(), &HashMap::new()).unwrap();
        assert_eq!(state.lock().unwrap().default, "multiaudio");
        assert!(state.lock().unwrap().calls.iter().any(|c| c.contains("slaves=bluez_output.A,bluez_output.B")));
        backend.stop().unwrap();
        assert_eq!(state.lock().unwrap().default, "speakers");
    }

    #[test]
    fn delay_runs_one_loopback_per_device() {
        let (mut backend, state) = fake(true);
        backend.start(&two(), &HashMap::from([("bluez_output.B".to_string(), 1.5)])).unwrap();
        assert_eq!(state.lock().unwrap().running, 2);
        backend.stop().unwrap();
        assert_eq!(state.lock().unwrap().running, 0);
    }

    #[test]
    fn missing_loopback_keeps_previous_output() {
        let (mut backend, state) = fake(false);
        let delays = HashMap::from([("bluez_output.A".to_string(), 1.0)]);
        assert_eq!(backend.start(&two(), &delays), Err("DELAY_UNSUPPORTED".to_string()));
        assert_eq!(state.lock().unwrap().default, "speakers");
        assert!(!state.lock().unwrap().loaded);
    }

    #[test]
    fn needs_two_known_devices() {
        let (mut backend, _) = fake(true);
        let one = vec!["bluez_output.A".to_string(), "nope".to_string()];
        assert_eq!(backend.start(&one, &HashMap::new()), Err("NEED_TWO".to_string()));
    }

    #[test]
    fn lists_programs_but_not_our_own_streams() {
        let sinks: Vec<Value> = serde_json::from_str(r#"[{"index":2,"name":"bluez_output.A"}]"#).unwrap();
        let inputs: Vec<Value> = serde_json::from_str(r#"[
            {"index":7,"sink":2,"mute":false,"volume":{"front-left":{"value_percent":"24%"}},
             "properties":{"application.name":"Google Chrome","media.name":"Playback"}},
            {"index":8,"sink":2,"properties":{"media.name":"multiaudio output"}},
            {"index":9,"sink":2,"properties":{"application.name":"pw-loopback"}}]"#).unwrap();
        let apps: Vec<AppStream> = inputs.iter().filter_map(|i| app_from(i, &sinks)).collect();
        assert_eq!(apps.len(), 1);
        assert_eq!((apps[0].id.as_str(), apps[0].volume), ("7", 24));
        assert_eq!(apps[0].output.as_deref(), Some("bluez_output.A"));
    }
}
