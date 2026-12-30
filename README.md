# HaftRokh for Linux (هفت‌رخ)

[English](README.md) | [فارسی](README.fa.md)

Lightweight Rust/GTK4 Linux port of [CodeMageIR/HaftRokh](https://github.com/CodeMageIR/HaftRokh), MIT licensed.

## Features

- **Solar Hijri (Jalali) Calendar**: Accurate 33-year-cycle date conversion, leap-year handling, Persian numerals (`۰-۹`), and right-to-left (RTL) layout.
- **System Tray Icon (`haftrokh tray`)**: Minimal `StatusNotifierItem` (D-Bus) day-number badge (white on dark mode, black on light mode, red on holidays/Fridays) with single-instance lock protection, compatible with **Noctalia**, **Waybar**, **KDE Plasma**, **XFCE**, and **GNOME** (with AppIndicator).
- **One-Click Autostart**: Toggle autostart directly from the calendar popup (`اجرا در نوار سیستم هنگام ورود`), the right-click tray menu (`شروع خودکار با سیستم`), or the CLI (`haftrokh autostart`).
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
  - `haftrokh autostart [enable|disable|status]`: Manages XDG autostart (and Hyprland startup rules when running inside Hyprland).

---

## Installation

### Arch Linux & CachyOS

Build and install directly from this repository using `makepkg`:

```bash
git clone [https://github.com/AlirezaSlriw/HaftRokh-Linux.git](https://github.com/AlirezaSlriw/HaftRokh-Linux.git)
cd HaftRokh-Linux/packaging/aur
makepkg -si
```

Recommended runtime extras (for Persian typography, Wayland clipboard, and notifications):

```bash
sudo pacman -S --needed ttf-vazirmatn wl-clipboard libnotify
```

*(Note: Once published to the AUR, `paru -S haftrokh` / `yay -S haftrokh` can be used directly.)*

### Fedora

Install runtime dependencies (and build dependencies if compiling from source):

```bash
# Runtime dependencies (install Vazirmatn font manually or via font packages for best Persian rendering)
sudo dnf install gtk4 gtk4-layer-shell curl wl-clipboard libnotify

# Build from source
sudo dnf install rust cargo gtk4-devel gtk4-layer-shell-devel
cargo test --locked
cargo build --release --locked
sudo install -Dm755 target/release/haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 packaging/ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 packaging/icons/ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

### Debian / Ubuntu / Linux Mint

On **Linux Mint 22+ / Ubuntu 24.04+ / Debian 13+**:

```bash
sudo apt update
sudo apt install libgtk-4-1 libgtk4-layer-shell0 curl xclip libnotify-bin fonts-vazirmatn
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

Download the latest `haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` and `.sha256` from [Releases](https://github.com/AlirezaSlriw/HaftRokh-Linux/releases):

```bash
sha256sum -c haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
cd haftrokh-v0.1.0-x86_64-unknown-linux-gnu
sudo install -Dm755 haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

---

## Desktop Environments

### Quick Start & Autostart (All Desktops)

Start the tray icon in the background (`fish` / `bash`):

```bash
haftrokh tray &
disown
```

Enable automatic startup on login using any of the following methods:

1. **GUI**: Open **HaftRokh** from your app launcher (or `haftrokh toggle`) and check **«اجرا در نوار سیستم هنگام ورود»** at the bottom of the popup (this also starts the tray icon immediately if it isn't running).
2. **Tray Menu**: Right-click the tray icon and check **«شروع خودکار با سیستم»**.
3. **CLI**:
   ```bash
   haftrokh autostart enable
   ```

### GNOME (Ubuntu, Fedora Workstation, Arch, Debian)

GNOME Shell does not ship a system tray or `wlr-layer-shell` out of the box, so HaftRokh adapts automatically:

1. **Top-Bar Tray Badge (Recommended)**:
   - Install the **AppIndicator and KStatusNotifierItem Support** extension:
     - **Ubuntu**: Included by default (`gnome-shell-extension-appindicator`).
     - **Fedora**: `sudo dnf install gnome-shell-extension-appindicator`
     - **Arch / CachyOS**: `sudo pacman -S gnome-shell-extension-appindicator`
     - Or install from [extensions.gnome.org](https://extensions.gnome.org/extension/615/appindicator-and-kstatusnotifieritem-support/) and enable it in the **Extensions** app (log out and back in once on Wayland if newly installed).
   - Open **HaftRokh** from the Activities overview (`Super` → type `HaftRokh`) and check **«اجرا در نوار سیستم هنگام ورود»** to display the Persian day-number badge in the top-right bar on every login.
   - Left-click the top-bar badge to toggle the calendar window; right-click for quick actions.
2. **Window Behavior & Custom Shortcut**:
   - The calendar opens as a compact, centered floating GTK4 window (`Esc` or clicking the tray icon closes it).
   - To bind a keyboard shortcut (e.g., `Super + Shift + C`): open **Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts**, click **+**, set **Name** to `HaftRokh`, **Command** to `haftrokh toggle`, and assign your shortcut.
   - On GNOME Wayland, ensure `wl-clipboard` (`wl-copy`) is installed so **کپی تاریخ** works cleanly.

### KDE Plasma, Cinnamon, MATE & XFCE

Works out of the box with no extra extensions:

- `haftrokh tray` places the Persian day-number badge in the system tray via `StatusNotifierItem`.
- Toggling autostart writes `$XDG_CONFIG_HOME/autostart/ir.codemage.HaftRokh.desktop` pointing to the resolved `haftrokh` binary path.

### Hyprland & Sway (Noctalia, Waybar)

- **Layer-Shell Popup**: `haftrokh toggle` renders as an anchored top-right Wayland overlay via `gtk4-layer-shell`.
- **Autostart**: Toggling autostart inside a Hyprland session writes both the XDG autostart file and `exec-once = /path/to/haftrokh tray` in `hyprland.conf` (or `hl.exec_cmd("/path/to/haftrokh tray")` inside `hl.on("hyprland.start", ...)` on CachyOS `config/autostart.lua`). A runtime `flock` guard in `haftrokh tray` prevents duplicate tray icons if both triggers fire at login.
- **Keybinds** (using `Super + Shift + C` so it does not conflict with CachyOS's default `Super + C` calculator shortcut):
  - Standard `hyprland.conf`:
    ```ini
    bind = SUPER SHIFT, C, exec, haftrokh toggle
    ```
  - CachyOS Hyprland (`~/.config/hypr/config/binds.lua`):
    ```lua
    hl.bind(mainMod .. " + Shift + C", hl.dsp.exec_cmd("haftrokh toggle"))
    ```
- **Waybar (`config.jsonc`)**: Use either Waybar's built-in `"tray"` module (with `haftrokh tray`), or a custom module:
  ```jsonc
  "custom/haftrokh": {
    "exec": "haftrokh status",
    "return-type": "json",
    "interval": 60,
    "on-click": "haftrokh toggle"
  }
  ```

---

## Useful CLI Commands

```bash
haftrokh copy               # copy today's date
haftrokh format DD-MM-YYYY  # change the copied format
haftrokh notify             # send a desktop notification for today
haftrokh update             # fetch newer Holidays.json / ImportantDates.json
haftrokh autostart status   # check autostart state
```

---

## Troubleshooting

- **Tray icon doesn't appear on GNOME**: Ensure **AppIndicator and KStatusNotifierItem Support** is installed and enabled in GNOME **Extensions**, and log out/in once after installing it.
- **Tray shows a generic calendar icon instead of the Persian day number**: Make sure you are running the latest build (where `StatusNotifierItem` leaves `icon_name` empty so hosts render `icon_pixmap`), then restart the tray (`pkill -f "haftrokh tray" && haftrokh tray & disown`).
- **App doesn't appear in launcher after user-local install (`~/.local/bin`)**: Copy `packaging/ir.codemage.HaftRokh.desktop` to `~/.local/share/applications/`, point `Exec=` to `~/.local/bin/haftrokh`, and run `update-desktop-database ~/.local/share/applications`.

---

## Differences from Upstream (C# Windows)

- **Tray + Panel/CLI architecture**: Uses `StatusNotifierItem` (`haftrokh tray`) for system trays, `haftrokh status` for Waybar/Polybar, and `haftrokh toggle` for a `gtk4-layer-shell` popup (with automatic standard-window fallback on GNOME/X11).
- **No Windows-specific APIs**: Windows Registry autostart, DWM accent color, and `UXTheme.dll` dark-mode detection are replaced with GTK4 theming, `org.freedesktop.portal.Settings` (`color-scheme`), XDG Base Directories (`~/.config/haftrokh`, `~/.local/share/haftrokh`), and XDG/Hyprland autostart.
- **Dynamic Cairo tray icon**: Renders a minimal transparent day-number badge instead of bundling 90+ `.ico` files.
