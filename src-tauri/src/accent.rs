//! Reads the operating system accent colour as "#rrggbb".

#[cfg(not(windows))]
mod platform {
    use std::process::Command;

    fn hex(rgb: [u8; 3]) -> String {
        format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
    }

    /// Portal reply: {"type":"v","data":[{"type":"(ddd)","data":[r,g,b]}]}, channels 0..1.
    /// Values outside that range mean "no preference".
    pub fn parse_portal(text: &str) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(text).ok()?;
        let rgb = value["data"][0]["data"].as_array()?;
        if rgb.len() != 3 {
            return None;
        }
        let mut out = [0u8; 3];
        for (slot, c) in out.iter_mut().zip(rgb) {
            let c = c.as_f64()?;
            if !(0.0..=1.0).contains(&c) {
                return None;
            }
            *slot = (c * 255.0).round() as u8;
        }
        Some(hex(out))
    }

    /// A custom KDE accent is in [General]; otherwise the scheme's selection colour is used.
    pub fn parse_kdeglobals(text: &str) -> Option<String> {
        let mut group = "";
        let (mut custom, mut selection) = (None, None);
        for line in text.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                group = name;
            } else if let Some((key, value)) = line.split_once('=') {
                let parts: Vec<u8> = value.split(',').filter_map(|p| p.parse().ok()).collect();
                let Ok(rgb) = <[u8; 3]>::try_from(parts) else { continue };
                match (group, key) {
                    ("General", "AccentColor") => custom = Some(hex(rgb)),
                    ("Colors:Selection", "BackgroundNormal") => selection = Some(hex(rgb)),
                    _ => {}
                }
            }
        }
        custom.or(selection)
    }

    pub fn read() -> Option<String> {
        let portal = Command::new("busctl")
            .args(["--user", "--timeout=3", "--json=short", "call", "org.freedesktop.portal.Desktop",
                "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings", "ReadOne", "ss",
                "org.freedesktop.appearance", "accent-color"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| parse_portal(&String::from_utf8_lossy(&o.stdout)));
        portal.or_else(|| {
            let dir = std::env::var_os("XDG_CONFIG_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))?;
            parse_kdeglobals(&std::fs::read_to_string(dir.join("kdeglobals")).ok()?)
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_portal_and_kde() {
            let reply = r#"{"type":"v","data":[{"type":"(ddd)","data":[1,0,0.5]}]}"#;
            assert_eq!(parse_portal(reply).as_deref(), Some("#ff0080"));
            assert_eq!(parse_portal(r#"{"data":[{"data":[-1,-1,-1]}]}"#), None);
            let scheme = "[Colors:Selection]\nBackgroundNormal=61,174,233\n";
            assert_eq!(parse_kdeglobals(scheme).as_deref(), Some("#3daee9"));
            let custom = format!("{scheme}[General]\nAccentColor=146,61,233\n");
            assert_eq!(parse_kdeglobals(&custom).as_deref(), Some("#923de9"));
        }
    }
}

#[cfg(windows)]
mod platform {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    pub fn read() -> Option<String> {
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\DWM").ok()?;
        let abgr: u32 = key.get_value("AccentColor").ok()?;
        let [r, g, b, _] = abgr.to_le_bytes();
        Some(format!("#{r:02x}{g:02x}{b:02x}"))
    }
}

pub use platform::read;
