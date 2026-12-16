//! Task planning helpers: due/start date parsing, validation and due badges.

use chrono::{Datelike, Duration, NaiveDate};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DueTone {
    Overdue,
    Today,
    Soon,
    Later,
}

/// Parse a strict `YYYY-MM-DD` date.
pub(crate) fn parse_iso_date(raw: &str) -> Option<NaiveDate> {
    let raw = raw.trim();
    if raw.len() != 10 {
        return None;
    }
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()
}

/// Resolve a quick date token (`today`, `tomorrow`, `yesterday`, `next-week`,
/// `none` or a strict ISO date) into the canonical stored string. `None` means
/// the input was not a date token at all (for quick-capture grammar) or invalid.
pub(crate) fn resolve_date_token(raw: &str, today: NaiveDate) -> Option<String> {
    let lower = raw.trim().to_lowercase();
    let date = match lower.as_str() {
        "today" => today,
        "tomorrow" => today + Duration::days(1),
        "yesterday" => today - Duration::days(1),
        "next-week" | "nextweek" => today + Duration::days(7),
        "none" => return Some(String::new()),
        _ => parse_iso_date(&lower)?,
    };
    Some(date.format("%Y-%m-%d").to_string())
}

/// Validate editor inputs. Empty strings are allowed (no date).
pub(crate) fn validate_plan_dates(due: &str, start: &str) -> Result<(), &'static str> {
    let due_trim = due.trim();
    let start_trim = start.trim();
    let due_date = if due_trim.is_empty() {
        None
    } else {
        Some(parse_iso_date(due_trim).ok_or("Due date should look like 2026-12-16")?)
    };
    let start_date = if start_trim.is_empty() {
        None
    } else {
        Some(parse_iso_date(start_trim).ok_or("Start date should look like 2026-12-16")?)
    };
    if let (Some(start_date), Some(due_date)) = (start_date, due_date) {
        if start_date > due_date {
            return Err("Start date cannot be after the due date");
        }
    }
    Ok(())
}

fn month_abbr(month: u32) -> &'static str {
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
        _ => "Dec",
    }
}

/// A compact label and tone for a due date shown on task rows and the agenda.
pub(crate) fn due_badge(due: &str, today: NaiveDate) -> Option<(String, DueTone)> {
    let date = parse_iso_date(due)?;
    let delta = (date - today).num_days();
    let badge = match delta {
        d if d < -1 => (format!("{}d late", -d), DueTone::Overdue),
        -1 => ("Yesterday".to_string(), DueTone::Overdue),
        0 => ("Today".to_string(), DueTone::Today),
        1 => ("Tomorrow".to_string(), DueTone::Soon),
        d if d <= 7 => (format!("In {d}d"), DueTone::Soon),
        _ => (
            if date.year() == today.year() {
                format!("{} {}", month_abbr(date.month()), date.day())
            } else {
                format!("{} {} {}", month_abbr(date.month()), date.day(), date.year())
            },
            DueTone::Later,
        ),
    };
    Some(badge)
}

/// Optional human note for a scheduled start date on the editor (`Starts ...`).
pub(crate) fn start_note(start: &str, today: NaiveDate) -> Option<String> {
    let date = parse_iso_date(start)?;
    let delta = (date - today).num_days();
    Some(match delta {
        d if d < 0 => "Started".to_string(),
        0 => "Starts today".to_string(),
        1 => "Starts tomorrow".to_string(),
        d => format!("Starts in {d} days"),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        due_badge, parse_iso_date, resolve_date_token, start_note, validate_plan_dates, DueTone,
    };
    use chrono::NaiveDate;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn strict_iso_dates_only() {
        assert_eq!(parse_iso_date("2026-12-16"), Some(day(2026, 12, 16)));
        assert_eq!(parse_iso_date(" 2026-01-05 "), Some(day(2026, 1, 5)));
        assert!(parse_iso_date("2026-2-5").is_none());
        assert!(parse_iso_date("16/12/2026").is_none());
        assert!(parse_iso_date("2026-02-30").is_none());
        assert!(parse_iso_date("").is_none());
    }

    #[test]
    fn quick_tokens_resolve_against_today() {
        let today = day(2026, 12, 16);
        assert_eq!(resolve_date_token("today", today).as_deref(), Some("2026-12-16"));
        assert_eq!(resolve_date_token("TOMORROW", today).as_deref(), Some("2026-12-17"));
        assert_eq!(resolve_date_token("yesterday", today).as_deref(), Some("2026-12-15"));
        assert_eq!(resolve_date_token("next-week", today).as_deref(), Some("2026-12-23"));
        assert_eq!(resolve_date_token("2026-12-31", today).as_deref(), Some("2026-12-31"));
        assert_eq!(resolve_date_token("none", today).as_deref(), Some(""));
        assert!(resolve_date_token("friday", today).is_none());
        assert!(resolve_date_token("2026-02-31", today).is_none());
    }

    #[test]
    fn tokens_roll_over_month_and_year_boundaries() {
        let today = day(2026, 12, 31);
        assert_eq!(resolve_date_token("tomorrow", today).as_deref(), Some("2027-01-01"));
        assert_eq!(resolve_date_token("next-week", today).as_deref(), Some("2027-01-07"));
        let leap = day(2028, 2, 28);
        assert_eq!(resolve_date_token("tomorrow", leap).as_deref(), Some("2028-02-29"));
    }

    #[test]
    fn validation_accepts_blank_and_ordered_dates() {
        assert!(validate_plan_dates("", "").is_ok());
        assert!(validate_plan_dates("2026-12-16", "").is_ok());
        assert!(validate_plan_dates("", "2026-12-16").is_ok());
        assert!(validate_plan_dates("2026-12-16", "2026-12-16").is_ok());
        assert!(validate_plan_dates("2026-12-20", "2026-12-16").is_ok());
        assert!(validate_plan_dates(" 2026-12-20 ", " ").is_ok());
    }

    #[test]
    fn validation_rejects_bad_shapes_and_reversed_ranges() {
        assert_eq!(
            validate_plan_dates("20-12-2026", ""),
            Err("Due date should look like 2026-12-16")
        );
        assert_eq!(
            validate_plan_dates("", "next week"),
            Err("Start date should look like 2026-12-16")
        );
        assert_eq!(
            validate_plan_dates("2026-12-16", "2026-12-17"),
            Err("Start date cannot be after the due date")
        );
    }

    #[test]
    fn due_badges_cover_overdue_today_soon_and_later() {
        let today = day(2026, 12, 16);
        assert_eq!(due_badge("", today), None);
        assert_eq!(due_badge("2026-12-12", today).unwrap().0, "4d late");
        assert_eq!(due_badge("2026-12-12", today).unwrap().1, DueTone::Overdue);
        assert_eq!(due_badge("2026-12-15", today).unwrap().0, "Yesterday");
        assert_eq!(due_badge("2026-12-16", today).unwrap().0, "Today");
        assert_eq!(due_badge("2026-12-16", today).unwrap().1, DueTone::Today);
        assert_eq!(due_badge("2026-12-17", today).unwrap().0, "Tomorrow");
        assert_eq!(due_badge("2026-12-20", today).unwrap().0, "In 4d");
        assert_eq!(due_badge("2026-12-23", today).unwrap().0, "In 7d");
        assert_eq!(due_badge("2026-12-24", today).unwrap().0, "Dec 24");
        assert_eq!(due_badge("2026-12-24", today).unwrap().1, DueTone::Later);
        assert_eq!(due_badge("2027-01-02", today).unwrap().0, "Jan 2 2027");
    }

    #[test]
    fn start_notes_describe_past_today_and_future() {
        let today = day(2026, 12, 16);
        assert_eq!(start_note("2026-12-15", today).as_deref(), Some("Started"));
        assert_eq!(start_note("2026-12-16", today).as_deref(), Some("Starts today"));
        assert_eq!(start_note("2026-12-17", today).as_deref(), Some("Starts tomorrow"));
        assert_eq!(start_note("2026-12-19", today).as_deref(), Some("Starts in 3 days"));
        assert_eq!(start_note("", today), None);
    }
}
