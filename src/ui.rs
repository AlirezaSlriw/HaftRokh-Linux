use crate::jalali::{self, Date};
use crate::settings;
use chrono::{Datelike, Local, NaiveDate, Weekday};
use gtk::{gdk, glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::{cell::Cell, process::Command, rc::Rc};

const CSS: &str = "
window { font-family: Vazirmatn, sans-serif; }
.root { padding: 12px; }
.title { font-weight: bold; font-size: 1.15em; }
.weekday { font-size: 0.85em; opacity: 0.7; padding-bottom: 4px; }
.day { min-width: 36px; min-height: 36px; padding: 0; }
.holiday { color: #e5484d; }
.today { background: #3584e4; color: white; }
.today.holiday { background: #e5484d; }
.meta { font-size: 0.85em; opacity: 0.75; }
.autostart { font-size: 0.85em; opacity: 0.85; }
";

fn ensure_tray_running() {
    let running = Command::new("pgrep")
        .args(["-f", "haftrokh tray"])
        .status()
        .is_ok_and(|s| s.success());
    if !running {
        let _ = Command::new(settings::current_exe_string())
            .arg("tray")
            .spawn();
    }
}

/// A second `haftrokh toggle` reaches the running instance and closes it.
pub fn toggle() {
    let app = gtk::Application::builder()
        .application_id("ir.codemage.HaftRokh")
        .build();
    app.connect_startup(|_| {
        let css = gtk::CssProvider::new();
        css.load_from_data(CSS);
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &css,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    });
    app.connect_activate(|app| match app.windows().first() {
        Some(w) => w.close(),
        None => build(app),
    });
    app.run_with_args::<&str>(&[]);
}

fn format_meta(g: NaiveDate, j: &Date) -> String {
    let weekday = jalali::WEEKDAYS[g.weekday().num_days_from_monday() as usize];
    let month = jalali::MONTHS[j.month as usize - 1];
    format!(
        "{} • {}",
        jalali::digits(&format!("{weekday}، {} {month} {}", j.day, j.year)),
        g.format("%Y-%m-%d")
    )
}

fn build(app: &gtk::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("هفت رخ")
        .icon_name("ir.codemage.HaftRokh")
        .resizable(false)
        .build();

    if gtk4_layer_shell::is_supported() {
        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.set_keyboard_mode(KeyboardMode::OnDemand);
        for edge in [Edge::Top, Edge::Right] {
            window.set_anchor(edge, true);
            window.set_margin(edge, 8);
        }
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.add_css_class("root");
    root.set_direction(gtk::TextDirection::Rtl);

    let header = gtk::CenterBox::new();
    // Keep header and its button labels LTR so Pango does not bidi-mirror ‹/›: `<  date  >`.
    header.set_direction(gtk::TextDirection::Ltr);
    let prev = gtk::Button::with_label("›");
    prev.add_css_class("flat");
    prev.set_direction(gtk::TextDirection::Ltr);
    let next = gtk::Button::with_label("‹");
    next.add_css_class("flat");
    next.set_direction(gtk::TextDirection::Ltr);
    let title = gtk::Label::new(None);
    title.add_css_class("title");
    header.set_start_widget(Some(&next));
    header.set_center_widget(Some(&title));
    header.set_end_widget(Some(&prev));

    let grid = gtk::Grid::builder()
        .row_spacing(2)
        .column_spacing(2)
        .column_homogeneous(true)
        .build();
    grid.set_direction(gtk::TextDirection::Rtl);

    let meta = gtk::Label::builder()
        .xalign(0.5)
        .justify(gtk::Justification::Center)
        .build();
    meta.add_css_class("meta");

    let events = gtk::Label::builder()
        .wrap(true)
        .max_width_chars(30)
        .xalign(0.5)
        .justify(gtk::Justification::Center)
        .build();

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    actions.set_direction(gtk::TextDirection::Rtl);
    actions.set_halign(gtk::Align::Center);
    let today_btn = gtk::Button::with_label("امروز");
    today_btn.add_css_class("flat");
    let copy_btn = gtk::Button::with_label("کپی تاریخ");
    copy_btn.add_css_class("flat");
    let close_btn = gtk::Button::with_label("بستن");
    close_btn.add_css_class("flat");
    actions.append(&today_btn);
    actions.append(&copy_btn);
    actions.append(&close_btn);

    let autostart_check = gtk::CheckButton::with_label("اجرا در نوار سیستم هنگام ورود");
    autostart_check.add_css_class("autostart");
    autostart_check.set_direction(gtk::TextDirection::Rtl);
    autostart_check.set_halign(gtk::Align::Center);
    autostart_check.set_active(settings::is_autostart_enabled());
    autostart_check.connect_toggled(|btn| {
        let want = btn.is_active();
        if settings::set_autostart(want).is_ok() {
            if want {
                ensure_tray_running();
            }
        } else {
            btn.set_active(!want);
        }
    });

    root.append(&header);
    root.append(&grid);
    root.append(&meta);
    root.append(&events);
    root.append(&actions);
    root.append(&autostart_check);
    window.set_child(Some(&root));

    let today_g = Local::now().date_naive();
    let today = jalali::from_gregorian(today_g);
    let shown = Rc::new(Cell::new((today.year, today.month)));
    let selected = Rc::new(Cell::new(today));

    let render = {
        let (grid, title, meta, events, selected) = (
            grid.clone(),
            title.clone(),
            meta.clone(),
            events.clone(),
            selected.clone(),
        );
        Rc::new(move |year: i32, month: u32| {
            while let Some(child) = grid.first_child() {
                grid.remove(&child);
            }
            title.set_text(&jalali::digits(&format!(
                "{} {}",
                jalali::MONTHS[month as usize - 1],
                year
            )));
            for (col, name) in ["ش", "ی", "د", "س", "چ", "پ", "ج"].iter().enumerate() {
                let lbl = gtk::Label::new(Some(name));
                lbl.add_css_class("weekday");
                if col == 6 {
                    lbl.add_css_class("holiday");
                }
                grid.attach(&lbl, col as i32, 0, 1, 1);
            }
            let data = crate::Data::load();
            let now_g = Local::now().date_naive();
            let now = jalali::from_gregorian(now_g);
            let mut date: NaiveDate = jalali::month_start(year, month);
            let offset = (date.weekday().num_days_from_monday() + 2) % 7;
            let mut cell = offset as i32;
            meta.set_text(&format_meta(date, &jalali::from_gregorian(date)));
            events.set_text(&if data.covers(year) {
                String::new()
            } else {
                "مناسبت‌های این سال موجود نیست".into()
            });
            loop {
                let j: Date = jalali::from_gregorian(date);
                if j.month != month {
                    break;
                }
                let button = gtk::Button::with_label(&jalali::digits(&j.day.to_string()));
                button.add_css_class("day");
                button.add_css_class("flat");
                let holiday = data.is_holiday(&j) || date.weekday() == Weekday::Fri;
                if holiday {
                    button.add_css_class("holiday");
                }
                let list = data.events(&j);
                let text = if list.is_empty() {
                    "مناسبتی ثبت نشده".into()
                } else {
                    button.set_tooltip_text(Some(&list.join("\n")));
                    list.join("\n")
                };
                let meta_text = format_meta(date, &j);
                if j == now {
                    button.add_css_class("today");
                    meta.set_text(&meta_text);
                    events.set_text(&text);
                    selected.set(j);
                }
                let (meta, events, selected) = (meta.clone(), events.clone(), selected.clone());
                button.connect_clicked(move |_| {
                    selected.set(j);
                    meta.set_text(&meta_text);
                    events.set_text(&text);
                });
                grid.attach(&button, cell % 7, 1 + cell / 7, 1, 1);
                cell += 1;
                date = date.succ_opt().unwrap();
            }
        })
    };
    render(today.year, today.month);

    for (button, step) in [(&prev, -1), (&next, 1)] {
        let (shown, render) = (shown.clone(), render.clone());
        button.connect_clicked(move |_| {
            let (y, m) = shown.get();
            let (ny, nm) = jalali::shift_month(y, m, step);
            shown.set((ny, nm));
            render(ny, nm);
        });
    }

    {
        let (shown, render) = (shown.clone(), render.clone());
        today_btn.connect_clicked(move |_| {
            let now = jalali::from_gregorian(Local::now().date_naive());
            shown.set((now.year, now.month));
            render(now.year, now.month);
        });
    }

    {
        let (selected, copy_btn_ref) = (selected.clone(), copy_btn.clone());
        copy_btn.connect_clicked(move |_| {
            let formatted = settings::apply(&settings::format(), &selected.get());
            if settings::copy(&formatted).is_ok() {
                copy_btn_ref.set_label("کپی شد ✓");
                let btn = copy_btn_ref.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(1200), move || {
                    btn.set_label("کپی تاریخ");
                });
            }
        });
    }

    {
        let w = window.clone();
        close_btn.connect_clicked(move |_| w.close());
    }

    let keys = gtk::EventControllerKey::new();
    let w = window.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);
    window.present();
}

