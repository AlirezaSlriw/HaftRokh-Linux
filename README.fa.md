<div dir="rtl">

# هفت‌رخ برای لینوکس (HaftRokh for Linux)

[English](README.md) | [فارسی](README.fa.md)

نسخه سبک لینوکسی مبتنی بر Rust و GTK4 از پروژه [CodeMageIR/HaftRokh](https://github.com/CodeMageIR/HaftRokh) با مجوز MIT.

## ویژگی‌ها

- **تقویم هجری شمسی (Jalali)**: تبدیل دقیق تاریخ با چرخه ۳۳ ساله، پشتیبانی از سال‌های کبیسه، اعداد فارسی (`۰-۹`) و چیدمان راست‌به‌چپ (RTL).
- **آیکون نوار سیستم (`haftrokh tray`)**: نشانگر مینیمال شماره روز بر بستر `StatusNotifierItem` (D-Bus) با رنگ سفید در حالت تیره، مشکی در حالت روشن و قرمز در تعطیلات/جمعه‌ها، همراه با قفل جلوگیری از اجرای چندباره؛ سازگار با **Noctalia**، **Waybar**، **KDE Plasma**، **XFCE** و **GNOME** (با افزونه AppIndicator).
- **اجرای خودکار تک‌کلیکی**: فعال‌سازی یا غیرفعال‌سازی مستقیم از پنجره تقویم (**«اجرا در نوار سیستم هنگام ورود»**)، منوی راست‌کلیک سینی (**«شروع خودکار با سیستم»**) یا خط فرمان (`haftrokh autostart`).
- **مناسبت‌ها و تعطیلات**: همراه با داده‌های رسمی تعطیلات (`Holidays.json`) و مناسبت‌ها (`ImportantDates.json`) و قابلیت به‌روزرسانی از مخزن اصلی با `haftrokh update` در مسیر `$XDG_DATA_HOME/haftrokh/`.
- **تطبیق میلادی**: نمایش تاریخ کامل شمسی و روز هفته در کنار تاریخ میلادی (`YYYY-MM-DD`) در پایین تقویم.
- **Wayland و X11**: استفاده از `gtk4-layer-shell` در کامپوزیتورهای پشتیبانی‌شده (مانند Hyprland، Sway و River) و بازگشت خودکار به پنجره استاندارد GTK4 در X11 یا GNOME.
- **CLI و یکپارچه‌سازی با پنل**:
  - `haftrokh tray`: اجرای آیکون نوار سیستم (کلیک چپ تقویم را باز/بسته می‌کند، کلیک راست منو را نشان می‌دهد).
  - `haftrokh toggle` (یا `haftrokh` بدون آرگومان): باز و بسته کردن تقویم به‌صورت تک‌نمونه.
  - `haftrokh status`: خروجی JSON سازگار با Waybar و Polybar (`text`، `tooltip`، `class` شامل `holiday` و `friday`).
  - `haftrokh copy`: کپی تاریخ امروز با فرمت تنظیم‌شده (`wl-copy` در Wayland و `xclip`/`xsel` در X11).
  - `haftrokh format [YYYY/MM/DD]`: خواندن یا تنظیم قالب تاریخ در `$XDG_CONFIG_HOME/haftrokh/format`.
  - `haftrokh notify`: ارسال اعلان دسکتاپ برای تاریخ و مناسبت‌های امروز با `notify-send`.
  - `haftrokh autostart [enable|disable|status]`: مدیریت اجرای خودکار XDG (و قوانین استارتاپ Hyprland در نشست‌های Hyprland).

---

## نصب

<p dir="rtl"><strong>Arch Linux و CachyOS</strong></p>

ساخت و نصب مستقیم از مخزن با `makepkg`:

```bash
git clone [https://github.com/AlirezaSlriw/HaftRokh-Linux.git](https://github.com/AlirezaSlriw/HaftRokh-Linux.git)
cd HaftRokh-Linux/packaging/aur
makepkg -si
```

بسته‌های پیشنهادی تکمیلی (برای فونت فارسی، clipboard در Wayland و اعلان‌ها):

```bash
sudo pacman -S --needed ttf-vazirmatn wl-clipboard libnotify
```

*(نکته: پس از انتشار در AUR، امکان نصب مستقیم با `paru -S haftrokh` یا `yay -S haftrokh` نیز فراهم می‌شود.)*

<p dir="rtl"><strong>Fedora</strong></p>

نصب وابستگی‌های اجرایی (و وابستگی‌های ساخت در صورت کامپایل از سورس):

```bash
# Runtime dependencies (install Vazirmatn font for best Persian rendering)
sudo dnf install gtk4 gtk4-layer-shell curl wl-clipboard libnotify

# Build from source
sudo dnf install rust cargo gtk4-devel gtk4-layer-shell-devel
cargo test --locked
cargo build --release --locked
sudo install -Dm755 target/release/haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 packaging/ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 packaging/icons/ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

<p dir="rtl"><strong>Debian / Ubuntu / Linux Mint</strong></p>

در **Linux Mint 22+**، **Ubuntu 24.04+** و **Debian 13+**:

```bash
sudo apt update
sudo apt install libgtk-4-1 libgtk4-layer-shell0 curl xclip libnotify-bin fonts-vazirmatn
```

سپس فایل فشرده آماده انتشار را نصب کنید یا از سورس بسازید:

```bash
sudo apt install cargo pkg-config libgtk-4-dev libgtk4-layer-shell-dev
cargo test --locked
cargo build --release --locked
sudo install -Dm755 target/release/haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 packaging/ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 packaging/icons/ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

*(نکته: در **Linux Mint 21.x** و **Ubuntu 22.04** به دلیل قدیمی‌تر بودن `glibc` و GTK4، از سورس بسازید.)*

<p dir="rtl"><strong>فایل فشرده آماده GitHub (x86_64)</strong></p>

فایل `haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` و `.sha256` را از صفحه [Releases](https://github.com/AlirezaSlriw/HaftRokh-Linux/releases) دانلود کنید:

```bash
sha256sum -c haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf haftrokh-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
cd haftrokh-v0.1.0-x86_64-unknown-linux-gnu
sudo install -Dm755 haftrokh /usr/local/bin/haftrokh
sudo install -Dm644 ir.codemage.HaftRokh.desktop /usr/share/applications/ir.codemage.HaftRokh.desktop
sudo install -Dm644 ir.codemage.HaftRokh.svg /usr/share/icons/hicolor/scalable/apps/ir.codemage.HaftRokh.svg
```

---

## محیط‌های دسکتاپ

<p dir="rtl"><strong>شروع سریع و اجرای خودکار (همه محیط‌ها)</strong></p>

اجرای آیکون نوار سیستم در پس‌زمینه (`fish` / `bash`):

```bash
haftrokh tray &
disown
```

فعال‌سازی اجرای خودکار هنگام ورود از هر یک از روش‌های زیر:

1. **رابط گرافیکی**: **هفت‌رخ** را از منوی برنامه‌ها (یا `haftrokh toggle`) باز کنید و تیک **«اجرا در نوار سیستم هنگام ورود»** را در پایین پنجره بزنید (در صورت اجرا نبودن، سینی بلافاصله بالا می‌آید).
2. **منوی سینی**: روی آیکون راست‌کلیک کنید و **«شروع خودکار با سیستم»** را فعال کنید.
3. **خط فرمان**: دستور زیر را اجرا کنید:

```bash
haftrokh autostart enable
```

<p dir="rtl"><strong>GNOME</strong></p>

GNOME Shell به‌صورت پیش‌فرض سینی سیستم و `wlr-layer-shell` ندارد، اما هفت‌رخ خودکار سازگار می‌شود:

1. **نشانگر نوار بالایی (پیشنهادی)**:
   - افزونه **AppIndicator and KStatusNotifierItem Support** را نصب کنید:
     - **Ubuntu**: به‌صورت پیش‌فرض موجود است (`gnome-shell-extension-appindicator`).
     - **Fedora**: `sudo dnf install gnome-shell-extension-appindicator`
     - **Arch / CachyOS**: `sudo pacman -S gnome-shell-extension-appindicator`
     - یا از [extensions.gnome.org](https://extensions.gnome.org/extension/615/appindicator-and-kstatusnotifieritem-support/) نصب و در برنامه **Extensions** فعال کنید (در Wayland پس از نصب یک‌بار logout/login کنید).
   - **هفت‌رخ** را از نمای Activities باز کنید و تیک **«اجرا در نوار سیستم هنگام ورود»** را بزنید تا شماره روز فارسی در نوار بالا ظاهر شود.
   - کلیک چپ تقویم را باز/بسته می‌کند و کلیک راست منوی سریع را نشان می‌دهد.
2. **رفتار پنجره و میانبر دلخواه**:
   - تقویم به‌صورت پنجره شناور و متمرکز GTK4 باز می‌شود (`Esc` یا کلیک روی سینی آن را می‌بندد).
   - برای تنظیم میانبر (مثلاً `Super + Shift + C`): به **Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts** بروید، **+** را بزنید، **Name** را `هفت‌رخ` و **Command** را `haftrokh toggle` بگذارید.
   - در GNOME Wayland برای عملکرد درست **کپی تاریخ**، `wl-clipboard` (`wl-copy`) را نصب داشته باشید.

<p dir="rtl"><strong>KDE Plasma، Cinnamon، MATE و XFCE</strong></p>

بدون نیاز به افزونه اضافه کار می‌کند:

- `haftrokh tray` شماره روز را از طریق `StatusNotifierItem` در سینی قرار می‌دهد.
- تغییر وضعیت اجرای خودکار، فایل `$XDG_CONFIG_HOME/autostart/ir.codemage.HaftRokh.desktop` را با مسیر واقعی باینری به‌روز می‌کند.

<p dir="rtl"><strong>Hyprland و Sway (Noctalia، Waybar)</strong></p>

- **پنجره Layer-Shell**: دستور `haftrokh toggle` با `gtk4-layer-shell` در گوشه بالا-راست نمایش داده می‌شود.
- **اجرای خودکار**: در نشست Hyprland هم فایل XDG autostart به‌روز می‌شود و هم `exec-once = /path/to/haftrokh tray` در `hyprland.conf` (یا `hl.exec_cmd("/path/to/haftrokh tray")` داخل `hl.on("hyprland.start", ...)` در `config/autostart.lua` روی CachyOS) همگام‌سازی می‌شود. قفل `flock` در `haftrokh tray` مانع اجرای دو نسخه هم‌زمان می‌شود.
- **میانبرها** (استفاده از `Super + Shift + C` برای جلوگیری از تداخل با میانبر calculator یعنی `Super + C` در CachyOS):
  - `hyprland.conf` استاندارد:
    ```ini
    bind = SUPER SHIFT, C, exec, haftrokh toggle
    ```
  - Hyprland در CachyOS (`~/.config/hypr/config/binds.lua`):
    ```lua
    hl.bind(mainMod .. " + Shift + C", hl.dsp.exec_cmd("haftrokh toggle"))
    ```
- **Waybar (`config.jsonc`)**: می‌توانید از ماژول `"tray"` خود Waybar (همراه با `haftrokh tray`) یا ماژول سفارشی استفاده کنید:
  ```jsonc
  "custom/haftrokh": {
    "exec": "haftrokh status",
    "return-type": "json",
    "interval": 60,
    "on-click": "haftrokh toggle"
  }
  ```

---

## دستورات کاربردی CLI

```bash
haftrokh copy               # کپی تاریخ امروز
haftrokh format DD-MM-YYYY  # تغییر قالب کپی
haftrokh notify             # ارسال اعلان desktop برای امروز
haftrokh update             # دریافت آخرین Holidays.json و ImportantDates.json
haftrokh autostart status   # بررسی وضعیت اجرای خودکار
```

---

## عیب‌یابی

- **آیکون سینی در GNOME دیده نمی‌شود**: مطمئن شوید **AppIndicator and KStatusNotifierItem Support** نصب و فعال است و پس از نصب یک‌بار logout/login کنید.
- **به‌جای شماره روز، آیکون عمومی تقویم نمایش داده می‌شود**: مطمئن شوید آخرین build را اجرا می‌کنید (که در آن `icon_name` خالی می‌ماند تا `icon_pixmap` نمایش داده شود) و سپس سینی را restart کنید (`pkill -f "haftrokh tray" && haftrokh tray & disown`).
- **برنامه پس از نصب در `~/.local/bin` در launcher نیست**: فایل `packaging/ir.codemage.HaftRokh.desktop` را به `~/.local/share/applications/` کپی کنید، `Exec=` را به `~/.local/bin/haftrokh` تغییر دهید و `update-desktop-database ~/.local/share/applications` را اجرا کنید.

---

## تفاوت‌ها با نسخه اصلی (C# Windows)

- **معماری سینی + CLI/پنل**: استفاده از `StatusNotifierItem` (`haftrokh tray`)، `haftrokh status` برای Waybar/Polybar و `haftrokh toggle` با `gtk4-layer-shell` (و بازگشت خودکار به پنجره استاندارد در GNOME/X11).
- **حذف وابستگی‌های Windows**: جایگزینی Registry، DWM و `UXTheme.dll` با تم GTK4، پورتال `org.freedesktop.portal.Settings` (`color-scheme`)، مسیرهای XDG و اجرای خودکار XDG/Hyprland.
- **آیکون پویای Cairo**: رسم نشانگر شفاف شماره روز به‌جای بسته‌بندی بیش از ۹۰ فایل `.ico`.

</div>
