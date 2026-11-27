extern crate chrono;

use chrono::{Datelike, NaiveDate, Weekday, Duration};

pub fn middle_day(year: u32) -> Option<Weekday> {
    let start = NaiveDate::from_ymd_opt(year as i32, 1, 1)?;
    let end = NaiveDate::from_ymd_opt(year as i32, 12, 31)?;
    let days = (end - start).num_days() + 1;

    if days % 2 == 0 {
        None
    } else {
        let middle_offset = days / 2;
        let middle_date = start + Duration::days(middle_offset);
        Some(middle_date.weekday())
    }
}