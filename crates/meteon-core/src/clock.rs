use std::time::{SystemTime, UNIX_EPOCH};

/// Current Unix timestamp in seconds from the real system clock.
pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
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

/// Howard Hinnant's civil_from_days algorithm (exact Gregorian date from Unix seconds, UTC).
pub fn unix_to_ymd(ts: i64) -> (i32, u32, u32) {
    let z = ts.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

/// Howard Hinnant's days_from_civil (days since 1970-01-01).
pub fn ymd_to_days(year: i32, month: u32, day: u32) -> i64 {
    let y = year as i64 - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as i64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) as u64 + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

pub fn format_ymd(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn parse_iso_date(s: &str) -> Option<(i32, u32, u32)> {
    let date_part = s.trim().split('T').next()?;
    let mut parts = date_part.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || d == 0 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

pub fn today_iso() -> String {
    let (y, m, d) = unix_to_ymd(now_unix());
    format_ymd(y, m, d)
}

pub fn unix_to_iso_date(ts: i64) -> String {
    let (y, m, d) = unix_to_ymd(ts);
    format_ymd(y, m, d)
}

pub fn shift_iso_days(iso: &str, delta_days: i64) -> Option<String> {
    let (y, m, d) = parse_iso_date(iso)?;
    let shifted = ymd_to_days(y, m, d) + delta_days;
    let (ny, nm, nd) = unix_to_ymd(shifted * 86_400);
    Some(format_ymd(ny, nm, nd))
}

pub fn days_between(a: &str, b: &str) -> Option<i64> {
    let (ay, am, ad) = parse_iso_date(a)?;
    let (by, bm, bd) = parse_iso_date(b)?;
    Some(ymd_to_days(by, bm, bd) - ymd_to_days(ay, am, ad))
}

/// 0 = Monday .. 6 = Sunday
pub fn weekday_mon0(year: i32, month: u32, day: u32) -> u32 {
    let days = ymd_to_days(year, month, day);
    (days + 3).rem_euclid(7) as u32
}

/// Build a 6-row (42-cell) Monday-first month grid. `None` = padding cell.
pub fn month_grid(year: i32, month: u32) -> Vec<Option<String>> {
    let first_wd = weekday_mon0(year, month, 1) as usize;
    let dim = days_in_month(year, month);
    let mut cells = vec![None; 42];
    for day in 1..=dim {
        let idx = first_wd + (day as usize - 1);
        if idx < cells.len() {
            cells[idx] = Some(format_ymd(year, month, day));
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gregorian_roundtrip_and_leap_years() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(unix_to_ymd(0), (1970, 1, 1));
        assert_eq!(ymd_to_days(1970, 1, 1), 0);
        assert_eq!(
            shift_iso_days("2024-02-28", 1).as_deref(),
            Some("2024-02-29")
        );
        assert_eq!(
            shift_iso_days("2025-02-28", 1).as_deref(),
            Some("2025-03-01")
        );
        assert_eq!(days_between("2026-01-01", "2026-01-31"), Some(30));
        assert_eq!(weekday_mon0(2026, 12, 26), 5); // Saturday
    }

    #[test]
    fn month_grid_has_42_cells_and_all_days() {
        let grid = month_grid(2026, 2);
        assert_eq!(grid.len(), 42);
        let filled: Vec<&String> = grid.iter().filter_map(|c| c.as_ref()).collect();
        assert_eq!(filled.len(), 28);
        assert_eq!(filled[0], "2026-02-01");
        assert_eq!(filled[27], "2026-02-28");
    }
}
