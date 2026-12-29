use crate::{jalali, long_date, notify, settings, Data};
use chrono::{Datelike, Local, NaiveDate, Weekday};
use gtk::cairo;
use ksni::{blocking::TrayMethods, menu::StandardItem, Icon, MenuItem, ToolTip, Tray};
use std::{
    env, io,
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

struct HaftRokhTray {
    quit: Arc<AtomicBool>,
}

fn spawn_self(arg: &str) {
    if let Ok(exe) = env::current_exe() {
        let _ = Command::new(exe).arg(arg).spawn();
    }
}

/// Detects dark mode via the freedesktop `color-scheme` portal (`1` = dark, `2` = light).
fn is_dark_mode() -> bool {
    let out = Command::new("busctl")
        .args([
            "--user",
            "call",
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
            "ReadOne",
            "ss",
            "org.freedesktop.appearance",
            "color-scheme",
        ])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let s = String::from_utf8_lossy(&o.stdout);
            // Output format: "v u 1" (1 = prefer-dark, 2 = prefer-light, 0 = no preference)
            !s.trim().ends_with(" 2")
        }
        _ => true,
    }
}

/// Renders a minimal 32x32 ARGB32 (network byte order) day number on a transparent background.
fn render_day_icon(day: u32, holiday: bool) -> Option<Icon> {
    const SIZE: i32 = 32;
    let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, SIZE, SIZE).ok()?;
    {
        let cr = cairo::Context::new(&surface).ok()?;
        let (r, g, b) = if holiday {
            (0.95, 0.32, 0.34)
        } else if is_dark_mode() {
            (1.0, 1.0, 1.0)
        } else {
            (0.0, 0.0, 0.0)
        };

        let label = jalali::digits(&day.to_string());
        cr.select_font_face("Vazirmatn", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(if day >= 10 { 22.0 } else { 26.0 });
        if let Ok(ext) = cr.text_extents(&label) {
            let x = (f64::from(SIZE) - ext.width()) / 2.0 - ext.x_bearing();
            let y = (f64::from(SIZE) - ext.height()) / 2.0 - ext.y_bearing();
            cr.set_source_rgb(r, g, b);
            cr.move_to(x, y);
            let _ = cr.show_text(&label);
        }
    }
    surface.flush();
    let stride = surface.stride() as usize;
    let raw = surface.data().ok()?;
    let mut argb = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for row in 0..SIZE as usize {
        let row_bytes = &raw[row * stride..row * stride + (SIZE as usize) * 4];
        for px in row_bytes.as_chunks::<4>().0 {
            // Native little-endian ARgb32 is [B, G, R, A]; SNI expects big-endian [A, R, G, B].
            argb.extend_from_slice(&[px[3], px[2], px[1], px[0]]);
        }
    }
    Some(Icon {
        width: SIZE,
        height: SIZE,
        data: argb,
    })
}

impl Tray for HaftRokhTray {
    fn id(&self) -> String {
        "ir.codemage.HaftRokh".into()
    }

    fn title(&self) -> String {
        let now = Local::now().date_naive();
        let j = jalali::from_gregorian(now);
        jalali::digits(&format!("{} {}", j.day, jalali::MONTHS[j.month as usize - 1]))
    }

    fn icon_name(&self) -> String {
        "ir.codemage.HaftRokh".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let now = Local::now().date_naive();
        let j = jalali::from_gregorian(now);
        let holiday = Data::load().is_holiday(&j) || now.weekday() == Weekday::Fri;
        render_day_icon(j.day, holiday).into_iter().collect()
    }

    fn tool_tip(&self) -> ToolTip {
        let now = Local::now().date_naive();
        let j = jalali::from_gregorian(now);
        let data = Data::load();
        let title = long_date(now, &j);
        let events = data.events(&j);
        let description = if events.is_empty() {
            now.format("%Y-%m-%d").to_string()
        } else {
            format!("{}\n{}", events.join("\n"), now.format("%Y-%m-%d"))
        };
        ToolTip {
            title,
            description,
            icon_name: "ir.codemage.HaftRokh".into(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        spawn_self("toggle");
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "باز کردن / بستن تقویم".into(),
                activate: Box::new(|_| spawn_self("toggle")),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "کپی تاریخ امروز".into(),
                activate: Box::new(|_| {
                    let today = jalali::from_gregorian(Local::now().date_naive());
                    let text = settings::apply(&settings::format(), &today);
                    let _ = settings::copy(&text);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "اعلان امروز".into(),
                activate: Box::new(|_| {
                    let _ = notify();
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "خروج".into(),
                activate: Box::new(|this: &mut Self| {
                    this.quit.store(true, Ordering::SeqCst);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn run() -> io::Result<()> {
    let quit = Arc::new(AtomicBool::new(false));
    let handle = HaftRokhTray {
        quit: Arc::clone(&quit),
    }
    .spawn()
    .map_err(|e| io::Error::other(format!("failed to start system tray: {e}")))?;

    let mut last_day: NaiveDate = Local::now().date_naive();
    while !quit.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_secs(1));
        let now = Local::now().date_naive();
        if now != last_day {
            last_day = now;
            handle.update(|_| {});
        }
    }
    handle.shutdown();
    Ok(())
}
