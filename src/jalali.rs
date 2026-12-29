use chrono::{Datelike, NaiveDate};

pub const MONTHS: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

/// Indexed from Monday, like chrono.
pub const WEEKDAYS: [&str; 7] = [
    "دوشنبه",
    "سه‌شنبه",
    "چهارشنبه",
    "پنجشنبه",
    "جمعه",
    "شنبه",
    "یکشنبه",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Returns true if `year` is a Solar Hijri leap year in the 33-year cycle.
#[cfg(test)]
pub fn is_leap_year(year: i32) -> bool {
    matches!(year.rem_euclid(33), 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30)
}

/// Number of days in a Solar Hijri `(year, month)` (1..=12).
#[cfg(test)]
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1..=6 => 31,
        7..=11 => 30,
        12 => {
            if is_leap_year(year) {
                30
            } else {
                29
            }
        }
        _ => 0,
    }
}

/// Shifts `(year, month)` by `step` months (positive or negative).
pub fn shift_month(year: i32, month: u32, step: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + step;
    (total.div_euclid(12), total.rem_euclid(12) as u32 + 1)
}

/// Gregorian to Jalali with the 33-year cycle; valid for current years (about 1244-1472 SH).
pub fn from_gregorian(d: NaiveDate) -> Date {
    let (gy, gm, gd) = (d.year(), d.month() as usize, d.day() as i32);
    let before = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let y2 = if gm > 2 { gy + 1 } else { gy };
    let mut days = 355666 + 365 * gy + (y2 + 3) / 4 - (y2 + 99) / 100 + (y2 + 399) / 400
        + gd
        + before[gm - 1];
    let mut year = -1595 + 33 * (days / 12053);
    days %= 12053;
    year += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        year += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let (month, day) = if days < 186 {
        (1 + days / 31, 1 + days % 31)
    } else {
        (7 + (days - 186) / 30, 1 + (days - 186) % 30)
    };
    Date {
        year,
        month: month as u32,
        day: day as u32,
    }
}

/// Gregorian date of the first day of a Jalali month.
pub fn month_start(year: i32, month: u32) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year + 621, 3, 15).unwrap();
    loop {
        let j = from_gregorian(d);
        if (j.year, j.month) >= (year, month) {
            return d;
        }
        d = d.succ_opt().unwrap();
    }
}

/// Converts a valid Jalali date to its Gregorian `NaiveDate`.
#[cfg(test)]
pub fn to_gregorian(j: &Date) -> Option<NaiveDate> {
    let max_day = days_in_month(j.year, j.month);
    if max_day == 0 || j.day == 0 || j.day > max_day {
        return None;
    }
    month_start(j.year, j.month).checked_add_signed(chrono::Duration::days(i64::from(j.day - 1)))
}

/// Replaces ASCII digits `0-9` with Persian digits `۰-۹`.
pub fn digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(n) if c.is_ascii_digit() => char::from_u32(0x06F0 + n).unwrap(),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn known_dates() {
        for ((gy, gm, gd), (y, m, d)) in [
            ((2021, 3, 20), (1399, 12, 30)),
            ((2021, 3, 21), (1400, 1, 1)),
            ((2024, 3, 19), (1402, 12, 29)),
            ((2024, 3, 20), (1403, 1, 1)),
            ((2025, 3, 20), (1403, 12, 30)),
            ((2025, 3, 21), (1404, 1, 1)),
            ((2026, 3, 20), (1404, 12, 29)),
            ((2026, 3, 21), (1405, 1, 1)),
            ((2026, 12, 29), (1405, 10, 8)),
            ((2030, 3, 20), (1408, 12, 30)),
            ((2030, 3, 21), (1409, 1, 1)),
        ] {
            let g = NaiveDate::from_ymd_opt(gy, gm, gd).unwrap();
            let j = Date {
                year: y,
                month: m,
                day: d,
            };
            assert_eq!(from_gregorian(g), j);
            assert_eq!(to_gregorian(&j), Some(g));
        }
    }

    #[test]
    fn month_starts_and_roundtrip() {
        for year in 1390..1420 {
            for month in 1..=12 {
                let start = month_start(year, month);
                let j = from_gregorian(start);
                assert_eq!((j.year, j.month, j.day), (year, month, 1));
                let len = days_in_month(year, month);
                let end = start + Duration::days(i64::from(len - 1));
                assert_eq!(
                    from_gregorian(end),
                    Date {
                        year,
                        month,
                        day: len
                    }
                );
                let next_day = end.succ_opt().unwrap();
                let next_j = from_gregorian(next_day);
                assert_eq!(next_j.day, 1);
            }
        }
    }

    #[test]
    fn leap_years_and_invalid_dates() {
        assert!(is_leap_year(1399));
        assert!(!is_leap_year(1400));
        assert!(is_leap_year(1403));
        assert!(!is_leap_year(1404));
        assert!(is_leap_year(1408));
        assert_eq!(days_in_month(1403, 12), 30);
        assert_eq!(days_in_month(1404, 12), 29);
        assert_eq!(days_in_month(1404, 13), 0);

        assert_eq!(
            to_gregorian(&Date {
                year: 1404,
                month: 12,
                day: 30
            }),
            None
        );
        assert_eq!(
            to_gregorian(&Date {
                year: 1404,
                month: 0,
                day: 1
            }),
            None
        );
    }

    #[test]
    fn month_shifting() {
        assert_eq!(shift_month(1405, 1, -1), (1404, 12));
        assert_eq!(shift_month(1405, 12, 1), (1406, 1));
        assert_eq!(shift_month(1405, 10, 0), (1405, 10));
    }

    #[test]
    fn persian_digits_formatting() {
        assert_eq!(digits("1405/10/08"), "۱۴۰۵/۱۰/۰۸");
        assert_eq!(digits("2026-12-29"), "۲۰۲۶-۱۲-۲۹");
        assert_eq!(digits("بدون تغییر"), "بدون تغییر");
    }
}
