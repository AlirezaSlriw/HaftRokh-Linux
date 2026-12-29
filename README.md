# HaftRokh for Linux (هفت‌رخ)

Lightweight Rust/GTK4 Linux port of [CodeMageIR/HaftRokh](https://github.com/CodeMageIR/HaftRokh), MIT licensed.

## Features

- **Solar Hijri (Jalali) Calendar**: Accurate 33-year-cycle date conversion, leap-year handling, Persian numerals (`۰-۹`), and right-to-left (RTL) layout.
- **System Tray Icon (`haftrokh tray`)**: Minimal `StatusNotifierItem` (D-Bus) day-number badge (white on dark mode, black on light mode, red on holidays/Fridays) that works in **Noctalia**, **Waybar**, **KDE Plasma**, **XFCE**, and **GNOME** (with AppIndicator).
- **Events & Holidays**: Bundles official Iranian holidays (`Holidays.json`) and occasions (`ImportantDates.json`) with `haftrokh update` to fetch newer upstream data into `$XDG_DATA_HOME/haftrokh/`.
- **Gregorian Cross-Reference**: Displays both the full Persian weekday/date and the corresponding Gregorian date (`YYYY-MM-DD`) in the calendar footer.
- **Wayland & X11**: Uses `gtk4-layer-shell` on supported Wayland compositors (Hyprland, Sway, River, etc.) and falls back to a standard GTK4 window on X11 or GNOME.
- **CLI & Panel Integration**:
  - `haftrokh tray`: System tray icon (left-click toggles calendar, right-click for menu).
  - `haftrokh toggle` (or `haftrokh` with no arguments): Single-instance popup calendar toggle.
  - `haftrokh status`: Waybar/Polybar-compatible JSON (`text`, `tooltip`, `class` with `holiday`/`friday`).
  - `haftrokh copy`: Copies today's formatted date (`wl-copy` on Wayland, `xclip`/`xsel` on X11).
  - `haftrokh format [YYYY/MM/DD]`: Gets or sets the date format in `$XDG_CONFIG_HOME/haftrokh/format`.
  - `haftrokh notify`: Sends a desktop notification with today's Persian date and events via `notify-send`.
  - `haftrokh autostart [enable|disable|status]`: Manages `$XDG_CONFIG_HOME/autostart/ir.codemage.HaftRokh.desktop` (starts `haftrokh tray` on login).

---

## Installation

### Arch Linux & CachyOS (AUR)

Using an AUR helper (`paru` or `yay`):

```bash
# Build from source
paru -S haftrokh
# or
yay -S haftrokh

# Or install the prebuilt binary package
paru -S haftrokh-bin
```

Recommended extras on Arch / CachyOS:

```bash
sudo pacman -S --needed ttf-vazirmatn wl-clipboard libnotify
```

Manual `makepkg` from this repo:

```bash
cd packaging/aur
makepkg -si
```

### Fedora

Install runtime dependencies (and build dependencies if compiling from source):

```bash
# Runtime dependencies
sudo dnf install gtk4 gtk4-layer-shell curl wl-clipboard libnotify

# Or build from source
sudo dnf install rust cargo gtk4-devel gtk4-layer-shell-devel
cargo test --locked
cargo build --release --locked
sudo install -Dm755 target/release/haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 packaging/ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 packaging/icons/ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

- **Fedora KDE / Sway / Hyprland**: `haftrokh tray` and `haftrokh toggle` work out of the box.
- **Fedora Workstation (GNOME)**: Install the **AppIndicator and KStatusNotifierItem Support** GNOME extension for the tray icon; the calendar popup automatically falls back to a standard GTK4 window.

### Debian / Ubuntu / Linux Mint

On **Linux Mint 22+ / Ubuntu 24.04+ / Debian 13+**:

```bash
sudo apt update
sudo apt install libgtk-4-1 libgtk4-layer-shell0 curl xclip libnotify-bin
```

Then install the prebuilt release tarball (below), or build from source:

```bash
sudo apt install cargo pkg-config libgtk-4-dev libgtk4-layer-shell-dev
cargo test --locked
cargo build --release --locked
sudo install -Dm755 target/release/haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 packaging/ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 packaging/icons/ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

*(Note: On **Linux Mint 21.x / Ubuntu 22.04**, build from source as shown above because the system `glibc` and GTK4 are older than the GitHub Release binary.)*

### Prebuilt GitHub Release Tarball (`x86_64`)

Download the latest `haftrokh-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz` and `.sha256` from [Releases](https://github.com/alirezaslriw/haftrokh-linux/releases):

```bash
sha256sum -c haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
cd haftrokh-v0.1.0-x86_64-unknown-linux-gnu
sudo install -Dm755 haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

---

## Usage & Desktop Configuration

### System Tray (Noctalia, KDE, XFCE, Waybar `tray`)

Start the tray icon in the background (`fish` / `bash`):

```bash
haftrokh tray &
disown
```

Enable automatic startup on login:

```bash
haftrokh autostart enable
```

### Hyprland (`hyprland.conf`)

Add to `~/.config/hypr/hyprland.conf`:

```ini
exec-once = haftrokh tray
bind = SUPER, C, exec, haftrokh toggle
```

### CachyOS Hyprland (Lua config: `binds.lua` / `autostart.lua`)

In `~/.config/hypr/config/binds.lua`:

```lua
hl.bind(mainMod .. " + C", hl.dsp.exec_cmd("haftrokh toggle"))
```

And to autostart the tray icon (or use `haftrokh autostart enable`):

```lua
hl.exec_once("haftrokh tray")
```

### Waybar (`config.jsonc`)

Use either Waybar's built-in `"tray"` module (with `haftrokh tray`), or a custom module:

```jsonc
"custom/haftrokh": {
  "exec": "haftrokh status",
  "return-type": "json",
  "interval": 60,
  "on-click": "haftrokh toggle"
}
```

### Useful CLI Commands

```bash
haftrokh copy               # copy today's date
haftrokh format DD-MM-YYYY  # change the copied format
haftrokh notify             # send a desktop notification for today
haftrokh update             # fetch newer Holidays.json / ImportantDates.json
```

---

## Differences from Upstream (C# Windows)

- **Tray + Panel/CLI architecture**: Uses `StatusNotifierItem` (`haftrokh tray`) for system trays, `haftrokh status` for Waybar/Polybar, and `haftrokh toggle` for a `gtk4-layer-shell` popup.
- **No Windows-specific APIs**: Windows Registry autostart, DWM accent color, and `UXTheme.dll` dark-mode detection are replaced with GTK4 theming, `org.freedesktop.portal.Settings` (`color-scheme`), XDG Base Directories (`~/.config/haftrokh`, `~/.local/share/haftrokh`), and XDG autostart (`~/.config/autostart/`).
- **Dynamic Cairo tray icon**: Renders a minimal transparent day-number badge instead of bundling 90+ `.ico` files.

## AUR Packaging Maintenance

To regenerate `.SRCINFO` before pushing to AUR:

```bash
cd packaging/aur
makepkg --printsrcinfo > .SRCINFO
# For haftrokh-bin:
makepkg --printsrcinfo -p PKGBUILD-bin > .SRCINFO
```
