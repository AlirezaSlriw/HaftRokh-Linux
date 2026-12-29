mod jalali;
mod settings;
mod tray;
mod ui;

use chrono::{Datelike, Local, Weekday};
use serde_json::{json, Value};
use std::{env, fs, io, process::Command};

const USAGE: &str = "\
usage: haftrokh [command]

commands:
  toggle                    toggle the calendar window (default)
  tray                      run system tray icon (StatusNotifierItem)
  status                    print Waybar/panel JSON for today
  copy                      copy today's formatted date to clipboard
  format [PATTERN]          show or set date format (e.g. YYYY/MM/DD)
  notify                    send a desktop notification for today
  autostart [enable|disable|status]
                            manage XDG login autostart
  update                    download latest Holidays.json and ImportantDates.json
  -h, --help                show this help message
  -V, --version             show version";

fn parse_json(s: &str) -> Option<Value> {
    serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()
}

/// A user's copy in the data directory wins over the one built into the program.
fn load(name: &str, builtin: &str) -> Value {
    settings::data_dir()
        .and_then(|d| fs::read_to_string(d.join(name)).ok())
        .and_then(|s| parse_json(&s))
        .or_else(|| parse_json(builtin))
        .unwrap_or(Value::Null)
}

pub struct Data {
    holidays: Value,
    dates: Value,
}

impl Data {
    pub fn load() -> Self {
        Data {
            holidays: load("Holidays.json", include_str!("../data/Holidays.json")),
            dates: load(
                "ImportantDates.json",
                include_str!("../data/ImportantDates.json"),
            ),
        }
    }

    #[cfg(test)]
    fn from_strings(holidays: &str, dates: &str) -> Self {
        Data {
            holidays: parse_json(holidays).unwrap_or(Value::Null),
            dates: parse_json(dates).unwrap_or(Value::Null),
        }
    }

    fn entries<'a>(data: &'a Value, j: &jalali::Date) -> Vec<&'a Value> {
        let key = format!("{:04}/{:02}/{:02}", j.year, j.month, j.day);
        data[j.year.to_string()]
            .as_array()
            .map(|a| a.iter().filter(|e| e["date"] == key.as_str()).collect())
            .unwrap_or_default()
    }

    pub fn covers(&self, year: i32) -> bool {
        !self.holidays[year.to_string()].is_null()
    }

    pub fn is_holiday(&self, j: &jalali::Date) -> bool {
        !Self::entries(&self.holidays, j).is_empty()
    }

    pub fn events(&self, j: &jalali::Date) -> Vec<&str> {
        Self::entries(&self.dates, j)
            .iter()
            .filter_map(|e| e["event"].as_str())
            .collect()
    }
}

pub(crate) fn long_date(now: chrono::NaiveDate, j: &jalali::Date) -> String {
    jalali::digits(&format!(
        "{}، {} {} {}",
        jalali::WEEKDAYS[now.weekday().num_days_from_monday() as usize],
        j.day,
        jalali::MONTHS[j.month as usize - 1],
        j.year
    ))
}

fn status() -> Value {
    let now = Local::now().date_naive();
    let j = jalali::from_gregorian(now);
    let data = Data::load();
    let holiday = data.is_holiday(&j);

    let mut tooltip = vec![long_date(now, &j)];
    tooltip.extend(
        data.events(&j)
            .iter()
            .map(|s| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")),
    );

    let mut class = Vec::new();
    if holiday {
        class.push("holiday");
    }
    if now.weekday() == Weekday::Fri {
        class.push("friday");
    }

    json!({
        "text": jalali::digits(&format!("{} {}", j.day, jalali::MONTHS[j.month as usize - 1])),
        "tooltip": tooltip.join("\n"),
        "class": class,
    })
}

pub(crate) fn notify() -> io::Result<()> {
    let now = Local::now().date_naive();
    let j = jalali::from_gregorian(now);
    let data = Data::load();
    let summary = long_date(now, &j);
    let events = data.events(&j);
    let body = if events.is_empty() {
        now.format("%Y-%m-%d").to_string()
    } else {
        format!("{}\n{}", events.join(" • "), now.format("%Y-%m-%d"))
    };
    let ok = Command::new("notify-send")
        .args(["-a", "HaftRokh", "-i", "ir.codemage.HaftRokh", &summary, &body])
        .status()?
        .success();
    if ok {
        Ok(())
    } else {
        Err(io::Error::other("notify-send failed"))
    }
}

fn run(args: &[&str]) -> io::Result<()> {
    let today = jalali::from_gregorian(Local::now().date_naive());
    match args {
        [] | ["toggle"] => ui::toggle(),
        ["tray"] => tray::run()?,
        ["status"] => println!("{}", status()),
        ["copy"] => {
            let text = settings::apply(&settings::format(), &today);
            settings::copy(&text)?;
            println!("copied {text}");
        }
        ["format"] => println!("{}", settings::format()),
        ["format", value] => {
            settings::set_format(value)?;
            println!("example: {}", settings::apply(value, &today));
        }
        ["notify"] => notify()?,
        ["autostart"] | ["autostart", "status"] => {
            println!(
                "{}",
                if settings::is_autostart_enabled() {
                    "enabled"
                } else {
                    "disabled"
                }
            );
        }
        ["autostart", "enable"] => {
            settings::set_autostart(true)?;
            println!("autostart enabled");
        }
        ["autostart", "disable"] => {
            settings::set_autostart(false)?;
            println!("autostart disabled");
        }
        ["update"] => {
            settings::update()?;
            println!("data updated");
            if !Data::load().covers(today.year + 1) {
                println!("note: there is no data for {} yet", today.year + 1);
            }
        }
        ["-h"] | ["--help"] | ["help"] => println!("{USAGE}"),
        ["-V"] | ["--version"] | ["version"] => {
            println!("haftrokh {}", env!("CARGO_PKG_VERSION"));
        }
        _ => return Err(io::Error::other(USAGE)),
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Err(e) = run(&args) {
        eprintln!("haftrokh: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_parses_bom_and_events() {
        let holidays = "\u{feff}{\"1405\": [{\"date\": \"1405/01/01\"}]}";
        let dates = "\u{feff}{\"1405\": [{\"date\": \"1405/01/01\", \"event\": \"نوروز\"}, {\"date\": \"1405/01/01\", \"event\": \"روز جهانی نوروز\"}]}";
        let data = Data::from_strings(holidays, dates);
        let nowruz = jalali::Date {
            year: 1405,
            month: 1,
            day: 1,
        };
        let normal = jalali::Date {
            year: 1405,
            month: 1,
            day: 2,
        };
        assert!(data.covers(1405));
        assert!(!data.covers(1406));
        assert!(data.is_holiday(&nowruz));
        assert!(!data.is_holiday(&normal));
        assert_eq!(data.events(&nowruz), vec!["نوروز", "روز جهانی نوروز"]);
        assert!(data.events(&normal).is_empty());
    }

    #[test]
    fn builtin_data_is_valid() {
        let data = Data::from_strings(
            include_str!("../data/Holidays.json"),
            include_str!("../data/ImportantDates.json"),
        );
        assert!(data.covers(1404));
        assert!(data.covers(1405));
        assert!(data.is_holiday(&jalali::Date {
            year: 1405,
            month: 1,
            day: 1
        }));
    }
}
