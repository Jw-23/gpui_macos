//! Pure Rust calendar date and time types for `DatePicker` and `TimePicker`.

/// A Gregorian calendar date (`year`, `month` 1..=12, `day` 1..=31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MacDate {
    /// Four-digit year (e.g., `2026`).
    pub year: i32,
    /// Month in `1..=12`.
    pub month: u8,
    /// Day of month in `1..=31`.
    pub day: u8,
}

impl Default for MacDate {
    fn default() -> Self {
        Self::new(2026, 12, 22)
    }
}

impl MacDate {
    /// Creates a date clamped to valid month/day bounds.
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        let month = month.clamp(1, 12);
        let max_day = days_in_month(year, month);
        Self {
            year,
            month,
            day: day.clamp(1, max_day),
        }
    }

    /// Returns whether `self.year` is a Gregorian leap year.
    pub const fn is_leap_year(self) -> bool {
        is_leap_year(self.year)
    }

    /// Number of days in `self.month`.
    pub const fn days_in_month(self) -> u8 {
        days_in_month(self.year, self.month)
    }

    /// Day of week (`0 = Sunday`, `1 = Monday`, ..., `6 = Saturday`).
    pub const fn day_of_week(self) -> u8 {
        day_of_week(self.year, self.month, self.day)
    }

    /// Full English name of the month.
    pub const fn month_name(self) -> &'static str {
        month_name(self.month)
    }

    /// Short three-letter English month name.
    pub const fn short_month_name(self) -> &'static str {
        short_month_name(self.month)
    }

    /// Returns the first day of the previous month.
    pub const fn prev_month(self) -> Self {
        if self.month == 1 {
            Self {
                year: self.year - 1,
                month: 12,
                day: 1,
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
                day: 1,
            }
        }
    }

    /// Returns the first day of the next month.
    pub const fn next_month(self) -> Self {
        if self.month == 12 {
            Self {
                year: self.year + 1,
                month: 1,
                day: 1,
            }
        } else {
            Self {
                year: self.year,
                month: self.month + 1,
                day: 1,
            }
        }
    }

    /// Formats as ISO-8601 (`YYYY-MM-DD`).
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Formats as medium macOS date (`Dec 22, 2026`).
    pub fn format_medium(self) -> String {
        format!("{} {}, {}", self.short_month_name(), self.day, self.year)
    }
}

/// Returns whether `year` is a Gregorian leap year.
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of days in the given `(year, month)` (`month` in `1..=12`).
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Tomohiko Sakamoto algorithm returning `0 = Sunday ..= 6 = Saturday`.
pub const fn day_of_week(year: i32, month: u8, day: u8) -> u8 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let m_clamped = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let m = (m_clamped - 1) as usize;
    let d = day as i32;
    let dow = (y + y / 4 - y / 100 + y / 400 + T[m] + d).rem_euclid(7);
    dow as u8
}

/// Full English month name.
pub const fn month_name(month: u8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

/// Short three-letter English month name.
pub const fn short_month_name(month: u8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    }
}

/// A 24-hour wall-clock time (`hour` 0..=23, `minute` 0..=59).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MacTime {
    /// Hour in `0..=23`.
    pub hour: u8,
    /// Minute in `0..=59`.
    pub minute: u8,
}

impl Default for MacTime {
    fn default() -> Self {
        Self::new(9, 30)
    }
}

impl MacTime {
    /// Creates a time clamped to valid bounds.
    pub fn new(hour: u8, minute: u8) -> Self {
        Self {
            hour: hour.min(23),
            minute: minute.min(59),
        }
    }

    /// Formats as 24-hour `HH:MM`.
    pub fn format_24h(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Formats as 12-hour `h:MM AM/PM`.
    pub fn format_12h(self) -> String {
        let period = if self.hour < 12 { "AM" } else { "PM" };
        let h12 = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        format!("{}:{:02} {}", h12, self.minute, period)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_year_rules() {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
    }

    #[test]
    fn month_rollover_and_weekday() {
        let dec = MacDate::new(2026, 12, 22);
        assert_eq!(dec.next_month(), MacDate::new(2027, 1, 1));
        assert_eq!(MacDate::new(2026, 1, 15).prev_month(), MacDate::new(2025, 12, 1));
        // Dec 22, 2026 is a Tuesday (2).
        assert_eq!(dec.day_of_week(), 2);
        assert_eq!(dec.format_iso(), "2026-12-22");
        assert_eq!(dec.format_medium(), "Dec 22, 2026");
    }

    #[test]
    fn time_formatting() {
        assert_eq!(MacTime::new(0, 5).format_12h(), "12:05 AM");
        assert_eq!(MacTime::new(14, 30).format_12h(), "2:30 PM");
        assert_eq!(MacTime::new(14, 30).format_24h(), "14:30");
    }

    #[test]
    fn date_new_clamps_invalid_month_and_day() {
        assert_eq!(MacDate::new(2026, 0, 10), MacDate::new(2026, 1, 10));
        assert_eq!(MacDate::new(2026, 13, 10), MacDate::new(2026, 12, 10));
        assert_eq!(MacDate::new(2026, 4, 0), MacDate::new(2026, 4, 1));
        assert_eq!(MacDate::new(2026, 4, 31), MacDate::new(2026, 4, 30));
        assert_eq!(MacDate::new(2024, 2, 30), MacDate::new(2024, 2, 29));
        assert_eq!(MacDate::new(2026, 2, 29), MacDate::new(2026, 2, 28));
    }

    #[test]
    fn days_in_month_all_months_and_invalid() {
        let expected = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (idx, days) in expected.iter().enumerate() {
            assert_eq!(days_in_month(2026, (idx + 1) as u8), *days);
        }
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 0), 30);
        assert_eq!(days_in_month(2026, 13), 30);
    }

    #[test]
    fn day_of_week_known_dates() {
        // 2024-02-29 is Thursday (4)
        assert_eq!(MacDate::new(2024, 2, 29).day_of_week(), 4);
        // 2024-03-01 is Friday (5)
        assert_eq!(MacDate::new(2024, 3, 1).day_of_week(), 5);
        // 2026-01-01 is Thursday (4)
        assert_eq!(MacDate::new(2026, 1, 1).day_of_week(), 4);
        // 2026-12-31 is Thursday (4)
        assert_eq!(MacDate::new(2026, 12, 31).day_of_week(), 4);
    }

    #[test]
    fn month_names_valid_and_invalid() {
        assert_eq!(month_name(1), "January");
        assert_eq!(month_name(12), "December");
        assert_eq!(month_name(0), "");
        assert_eq!(month_name(13), "");
        assert_eq!(short_month_name(1), "Jan");
        assert_eq!(short_month_name(12), "Dec");
        assert_eq!(short_month_name(0), "");
        assert_eq!(short_month_name(13), "");
    }

    #[test]
    fn date_format_pads_single_digits() {
        let d = MacDate::new(2026, 1, 5);
        assert_eq!(d.format_iso(), "2026-01-05");
        assert_eq!(d.format_medium(), "Jan 5, 2026");
    }

    #[test]
    fn time_12h_noon_midnight_and_bounds() {
        assert_eq!(MacTime::new(0, 0).format_12h(), "12:00 AM");
        assert_eq!(MacTime::new(11, 59).format_12h(), "11:59 AM");
        assert_eq!(MacTime::new(12, 0).format_12h(), "12:00 PM");
        assert_eq!(MacTime::new(12, 1).format_12h(), "12:01 PM");
        assert_eq!(MacTime::new(23, 59).format_12h(), "11:59 PM");
        assert_eq!(MacTime::new(25, 61), MacTime::new(23, 59));
    }
}
