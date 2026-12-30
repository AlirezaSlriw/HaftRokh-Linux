use crate::jalali::Date;
use serde_json::Value;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const BASE: &str = "https://raw.githubusercontent.com/CodeMageIR/HaftRokh/refs/heads/main/Assets/";
pub const DEFAULT_FORMAT: &str = "YYYY/MM/DD";
const HYPR_MARKER: &str = "# haftrokh-autostart";

pub fn current_exe_string() -> String {
    env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(str::to_owned))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "haftrokh".into())
}

fn autostart_desktop_entry(exe: &str) -> String {
    format!(
        "\
[Desktop Entry]
Type=Application
Name=HaftRokh
Name[fa]=هفت‌رخ
Comment=Persian (Solar Hijri) Calendar
TryExec={exe}
Exec={exe} tray
Icon=ir.codemage.HaftRokh
Terminal=false
Categories=Utility;Calendar;
X-GNOME-Autostart-enabled=true
"
    )
}

fn xdg_dir(var: &str, fallback: &str) -> Option<PathBuf> {
    env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(fallback)))
}

fn dir(var: &str, fallback: &str) -> Option<PathBuf> {
    xdg_dir(var, fallback).map(|p| p.join("haftrokh"))
}

pub fn data_dir() -> Option<PathBuf> {
    dir("XDG_DATA_HOME", ".local/share")
}

fn format_file() -> Option<PathBuf> {
    dir("XDG_CONFIG_HOME", ".config").map(|d| d.join("format"))
}

pub fn autostart_file() -> Option<PathBuf> {
    xdg_dir("XDG_CONFIG_HOME", ".config")
        .map(|d| d.join("autostart").join("ir.codemage.HaftRokh.desktop"))
}

fn hypr_autostart_target() -> Option<(PathBuf, bool)> {
    let config_root = xdg_dir("XDG_CONFIG_HOME", ".config")?.join("hypr");
    let lua = config_root.join("config").join("autostart.lua");
    if lua.is_file() {
        return Some((lua, true));
    }
    let conf = config_root.join("hyprland.conf");
    if conf.is_file() {
        return Some((conf, false));
    }
    None
}

fn sync_hyprland_autostart(exe: &str, enabled: bool) -> io::Result<()> {
    let Some((path, is_lua)) = hypr_autostart_target() else {
        return Ok(());
    };
    let existing = fs::read_to_string(&path)?;
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|line| !line.contains(HYPR_MARKER) && !line.contains("haftrokh tray"))
        .map(str::to_owned)
        .collect();

    if enabled {
        let escaped = exe.replace('\\', "\\\\").replace('"', "\\\"");
        if is_lua {
            let entry = format!("    hl.exec_cmd(\"{escaped} tray\") -- {HYPR_MARKER}");
            if let Some(pos) = lines
                .iter()
                .position(|l| l.contains("hyprland.start") && l.contains("function"))
            {
                lines.insert(pos + 1, entry);
            } else {
                // Don't append bare calls outside hl.on("hyprland.start", ...).
                return Ok(());
            }
        } else {
            lines.push(format!("exec-once = {exe} tray {HYPR_MARKER}"));
        }
    }

    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    fs::write(path, out)
}


pub fn is_autostart_enabled() -> bool {
    let xdg_ok = autostart_file().is_some_and(|p| p.is_file());
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        if let Some((path, _)) = hypr_autostart_target() {
            return fs::read_to_string(path)
                .is_ok_and(|c| c.lines().any(|l| l.contains("haftrokh tray")));
        }
    }
    xdg_ok
}

pub fn set_autostart(enabled: bool) -> io::Result<()> {
    let file = autostart_file().ok_or_else(|| io::Error::other("HOME is not set"))?;
    set_autostart_at(&file, enabled)?;
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        let exe = current_exe_string();
        sync_hyprland_autostart(&exe, enabled)?;
    }
    Ok(())
}

fn set_autostart_at(file: &Path, enabled: bool) -> io::Result<()> {
    if enabled {
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        let exe = current_exe_string();
        fs::write(file, autostart_desktop_entry(&exe))
    } else {
        match fs::remove_file(file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }
}

pub fn format() -> String {
    format_file()
        .and_then(|f| fs::read_to_string(f).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_FORMAT.into())
}

pub fn set_format(value: &str) -> io::Result<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(io::Error::other("format cannot be empty"));
    }
    let file = format_file().ok_or_else(|| io::Error::other("HOME is not set"))?;
    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(file, trimmed)
}

pub fn apply(format: &str, j: &Date) -> String {
    format
        .replace("YYYY", &j.year.to_string())
        .replace("MM", &format!("{:02}", j.month))
        .replace("DD", &format!("{:02}", j.day))
}

fn pipe_clipboard(bin: &str, args: &[&str], text: &str) -> bool {
    let Ok(mut child) = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().is_ok_and(|s| s.success())
}

pub fn copy(text: &str) -> io::Result<()> {
    let wayland = env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    if wayland
        && Command::new("wl-copy")
            .arg("--")
            .arg(text)
            .status()
            .is_ok_and(|s| s.success())
    {
        return Ok(());
    }
    if pipe_clipboard("xclip", &["-selection", "clipboard"], text)
        || pipe_clipboard("xsel", &["--clipboard", "--input"], text)
        || (!wayland
            && Command::new("wl-copy")
                .arg("--")
                .arg(text)
                .status()
                .is_ok_and(|s| s.success()))
    {
        return Ok(());
    }
    Err(io::Error::other(
        "clipboard copy failed (install wl-clipboard on Wayland or xclip/xsel on X11)",
    ))
}

/// Downloads both files and replaces the local copies only if both are valid.
pub fn update() -> io::Result<()> {
    let dir = data_dir().ok_or_else(|| io::Error::other("HOME is not set"))?;
    let mut files = Vec::new();
    for name in ["Holidays.json", "ImportantDates.json"] {
        let out = Command::new("curl")
            .args(["-fsSL", "--max-time", "30"])
            .arg(format!("{BASE}{name}"))
            .output()?;
        let text = String::from_utf8_lossy(&out.stdout)
            .trim_start_matches('\u{feff}')
            .to_string();
        let valid = out.status.success()
            && serde_json::from_str::<Value>(&text)
                .is_ok_and(|v| v.as_object().is_some_and(|o| !o.is_empty()));
        if !valid {
            return Err(io::Error::other(format!(
                "could not download a valid {name}"
            )));
        }
        files.push((name, text));
    }
    fs::create_dir_all(&dir)?;
    for (name, text) in files {
        let tmp = dir.join(format!("{name}.tmp"));
        fs::write(&tmp, text)?;
        fs::rename(tmp, dir.join(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_formats() {
        let j = Date {
            year: 1405,
            month: 1,
            day: 9,
        };
        assert_eq!(apply("YYYY/MM/DD", &j), "1405/01/09");
        assert_eq!(apply("DD-MM-YYYY", &j), "09-01-1405");
        assert_eq!(apply("YYYY.MM.DD", &j), "1405.01.09");
    }

    #[test]
    fn autostart_toggle_file() {
        let base = env::temp_dir().join(format!("haftrokh-test-{}", std::process::id()));
        let file = base.join("autostart").join("ir.codemage.HaftRokh.desktop");
        assert!(!file.exists());
        set_autostart_at(&file, true).unwrap();
        assert!(file.is_file());
        let content = fs::read_to_string(&file).unwrap();
        assert!(content.contains("TryExec="));
        assert!(content.contains("Exec="));
        assert!(content.contains(" tray\n"));
        set_autostart_at(&file, false).unwrap();
        assert!(!file.exists());
        set_autostart_at(&file, false).unwrap();
        let _ = fs::remove_dir_all(&base);
    }
}

