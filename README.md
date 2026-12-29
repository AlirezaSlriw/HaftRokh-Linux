# HaftRokh for Linux (هفت‌رخ)

Lightweight Rust/GTK4 Linux port of [CodeMageIR/HaftRokh](https://github.com/CodeMageIR/HaftRokh), MIT licensed.

## Features

- **Solar Hijri (Jalali) Calendar**: Accurate 33-year-cycle date conversion, leap-year handling, Persian numerals (`۰-۹`), and right-to-left (RTL) layout.
- **Events & Holidays**: Bundles official Iranian holidays (`Holidays.json`) and occasions (`ImportantDates.json`) with `haftrokh update` to fetch newer upstream data into `$XDG_DATA_HOME/haftrokh/`.
- **Gregorian Cross-Reference**: Displays both the full Persian weekday/date and the corresponding Gregorian date (`YYYY-MM-DD`) in the calendar footer.
- **Wayland & X11**: Uses `gtk4-layer-shell` on supported Wayland compositors (Hyprland, Sway, River, etc.) and falls back to a standard GTK4 window on X11 or GNOME.
- **Panel & CLI Integration**:
  - `haftrokh tray`: Runs a system tray icon (`StatusNotifierItem` over D-Bus) for Noctalia, KDE, Waybar `tray`, or any SNI-compatible panel (left-click toggles calendar, right-click for menu).
  - `haftrokh status`: Waybar/Polybar-compatible JSON (`text`, `tooltip`, `class` with `holiday`/`friday`).
  - `haftrokh toggle` (or `haftrokh` with no arguments): Single-instance popup calendar toggle.
  - `haftrokh copy`: Copies today's formatted date (`wl-copy` on Wayland, `xclip`/`xsel` on X11).
  - `haftrokh format [YYYY/MM/DD]`: Gets or sets the date format in `$XDG_CONFIG_HOME/haftrokh/format`.
  - `haftrokh notify`: Sends a desktop notification with today's Persian date and events via `notify-send`.
  - `haftrokh autostart [enable|disable|status]`: Manages `$XDG_CONFIG_HOME/autostart/ir.codemage.HaftRokh.desktop`.

## Installation

### Arch Linux / CachyOS (AUR)

Using an AUR helper (`paru` or `yay`):

```bash
# Build from source
paru -S haftrokh
# or
yay -S haftrokh

# Or install the prebuilt binary package
paru -S haftrokh-bin
```

### Manual `makepkg`

```bash
cd packaging/aur
makepkg -si
```

### Prebuilt GitHub Release Tarball

Download the latest `haftrokh-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz` and `.sha256` from [Releases](https://github.com/alirezaslriw/haftrokh-linux/releases):

```bash
sha256sum -c haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
cd haftrokh-v0.1.0-x86_64-unknown-linux-gnu
sudo install -Dm755 haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

### Build from Source

```bash
sudo pacman -S --needed rust gtk4 gtk4-layer-shell curl wl-clipboard
cargo test --locked
cargo build --release --locked
```

Optional runtime packages:
- `ttf-vazirmatn` for the recommended Persian UI font
- `wl-clipboard` (Wayland) or `xclip`/`xsel` (X11) for clipboard copy
- `libnotify` for `haftrokh notify`

## Panel & Compositor Integration

Hyprland (`hyprland.conf`):

```ini
bind = SUPER, J, exec, haftrokh toggle
```

Waybar (`config.jsonc`):

```jsonc
"custom/haftrokh": {
  "exec": "haftrokh status",
  "return-type": "json",
  "interval": 60,
  "on-click": "haftrokh toggle"
}
```

## Differences from Upstream (C# Windows)

- **Panel/CLI-first instead of a Windows NotifyIcon daemon**: On Linux, status bars (Waybar, Polybar) and compositors handle tray/bar widgets natively via `haftrokh status` and `haftrokh toggle`, avoiding a permanently running background GUI process.
- **No Windows-specific APIs**: Windows Registry autostart, DWM accent color, and `UXTheme.dll` dark-mode detection are replaced with GTK4 theming, XDG Base Directories (`~/.config/haftrokh`, `~/.local/share/haftrokh`), and XDG autostart (`.config/autostart/`).
- **No external `.ico` day-number bundle**: Uses a single scalable vector icon (`ir.codemage.HaftRokh.svg`) and text/JSON status output.

## AUR Packaging Maintenance

To regenerate `.SRCINFO` before pushing to AUR:

```bash
cd packaging/aur
makepkg --printsrcinfo > .SRCINFO
# For haftrokh-bin:
makepkg --printsrcinfo -p PKGBUILD-bin > .SRCINFO
```
