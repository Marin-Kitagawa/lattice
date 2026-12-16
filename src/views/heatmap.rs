//! Habit heatmap: a GitHub-style calendar grid of how much of each day's habit
//! slate was kept, built from the same ratios the rest of the app uses.

use chrono::{Datelike, Duration, NaiveDate};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HeatCell {
    pub day: String,
    pub ratio: f32,
    /// Inside the visible range (from the Monday start through today).
    pub active: bool,
    pub is_today: bool,
    /// 0 = nothing kept, 1..=4 = increasing completion (4 = a perfect day).
    pub level: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Heatmap {
    pub columns: Vec<Vec<HeatCell>>,
    pub month_labels: Vec<Option<&'static str>>,
    pub active_days: usize,
    pub logged_days: usize,
    pub perfect_days: usize,
    /// Average ratio over days with any progress at all.
    pub average_logged: f32,
}

/// Map a 0..=1 completion ratio to one of five intensity levels.
pub(crate) fn heat_level(ratio: f32) -> u8 {
    let r = ratio.clamp(0.0, 1.0);
    if r <= 0.0 {
        0
    } else if r < 0.34 {
        1
    } else if r < 0.67 {
        2
    } else if r < 0.999 {
        3
    } else {
        4
    }
}

fn month_abbr(month: u32) -> &'static str {
    match month {
        1 => "JAN",
        2 => "FEB",
        3 => "MAR",
        4 => "APR",
        5 => "MAY",
        6 => "JUN",
        7 => "JUL",
        8 => "AUG",
        9 => "SEP",
        10 => "OCT",
        11 => "NOV",
        _ => "DEC",
    }
}

/// Build `weeks` columns of Monday-to-Sunday cells ending with the week that
/// contains `today`. Days after today are present as inactive placeholders so
/// the grid stays rectangular.
pub(crate) fn build_heatmap(
    today: NaiveDate,
    weeks: usize,
    ratio_for_day: impl Fn(&str) -> f32,
) -> Heatmap {
    let weeks = weeks.max(1);
    let today_offset = today.weekday().num_days_from_monday() as i64;
    let start_monday = today - Duration::days(today_offset + 7 * (weeks as i64 - 1));
    let mut columns = Vec::with_capacity(weeks);
    let mut month_labels = Vec::with_capacity(weeks);
    let mut previous_month = 0u32;
    let mut active_days = 0usize;
    let mut logged_days = 0usize;
    let mut perfect_days = 0usize;
    let mut ratio_sum = 0.0f32;

    for week in 0..weeks {
        let monday = start_monday + Duration::days(7 * week as i64);
        let month = monday.month();
        month_labels.push(if month != previous_month {
            Some(month_abbr(month))
        } else {
            None
        });
        previous_month = month;

        let mut column = Vec::with_capacity(7);
        for weekday in 0..7 {
            let date = monday + Duration::days(weekday as i64);
            let active = date <= today;
            let day = date.format("%Y-%m-%d").to_string();
            let ratio = if active {
                ratio_for_day(&day).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let level = if active { heat_level(ratio) } else { 0 };
            if active {
                active_days += 1;
                if ratio > 0.0 {
                    logged_days += 1;
                    ratio_sum += ratio;
                }
                if level == 4 {
                    perfect_days += 1;
                }
            }
            column.push(HeatCell {
                day,
                ratio,
                active,
                is_today: date == today,
                level,
            });
        }
        columns.push(column);
    }

    let average_logged = if logged_days > 0 {
        ratio_sum / logged_days as f32
    } else {
        0.0
    };
    Heatmap {
        columns,
        month_labels,
        active_days,
        logged_days,
        perfect_days,
        average_logged,
    }
}

#[cfg(test)]
mod tests {
    use super::{build_heatmap, heat_level, Heatmap};
    use chrono::{Datelike, NaiveDate, Weekday};

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn fixed(today: NaiveDate, weeks: usize, ratio: f32) -> Heatmap {
        build_heatmap(today, weeks, move |_| ratio)
    }

    #[test]
    fn intensity_thresholds_are_monotonic() {
        assert_eq!(heat_level(-1.0), 0);
        assert_eq!(heat_level(0.0), 0);
        assert_eq!(heat_level(0.01), 1);
        assert_eq!(heat_level(0.339), 1);
        assert_eq!(heat_level(0.34), 2);
        assert_eq!(heat_level(0.669), 2);
        assert_eq!(heat_level(0.67), 3);
        assert_eq!(heat_level(0.998), 3);
        assert_eq!(heat_level(0.999), 4);
        assert_eq!(heat_level(1.0), 4);
        assert_eq!(heat_level(9.0), 4);
    }

    #[test]
    fn grid_is_weeks_by_seven_and_every_column_starts_on_monday() {
        let today = date(2026, 12, 16); // Wednesday
        let heat = fixed(today, 16, 0.5);
        assert_eq!(heat.columns.len(), 16);
        assert_eq!(heat.month_labels.len(), 16);
        for column in &heat.columns {
            assert_eq!(column.len(), 7);
            for (index, cell) in column.iter().enumerate() {
                let parsed = NaiveDate::parse_from_str(&cell.day, "%Y-%m-%d").unwrap();
                assert_eq!(parsed.weekday().num_days_from_monday() as usize, index);
            }
            let first = NaiveDate::parse_from_str(&column[0].day, "%Y-%m-%d").unwrap();
            assert_eq!(first.weekday(), Weekday::Mon);
            let last = NaiveDate::parse_from_str(&column[6].day, "%Y-%m-%d").unwrap();
            assert_eq!(last.weekday(), Weekday::Sun);
        }
    }

    #[test]
    fn last_column_contains_today_and_future_days_are_inactive() {
        let today = date(2026, 12, 16); // Wednesday
        let heat = fixed(today, 4, 0.8);
        let last = heat.columns.last().unwrap();
        assert!(last[2].is_today, "Wednesday is index 2");
        assert!(last[2].active);
        assert!(!last[3].active, "Thursday is in the future");
        assert!(!last[6].active);
        assert_eq!(heat.active_days, 4 * 7 - 4);
        assert_eq!(last[3].ratio, 0.0);
        assert_eq!(last[3].level, 0);
    }

    #[test]
    fn range_starts_on_a_monday_and_counts_every_active_day() {
        let today = date(2026, 12, 16); // Wednesday
        let heat = fixed(today, 1, 0.0);
        assert_eq!(heat.columns[0][0].day, "2026-12-14");
        assert_eq!(heat.columns[0][0].level, 0);
        assert_eq!(heat.columns[0][0].active, true);
        assert_eq!(heat.active_days, 3);
    }

    #[test]
    fn ratios_come_from_the_day_callback_and_feed_the_summary() {
        let today = date(2026, 12, 16);
        let heat = build_heatmap(today, 2, |day| match day {
            "2026-12-16" => 1.0,
            "2026-12-15" => 0.5,
            "2026-12-14" => 0.0,
            _ => 0.25,
        });
        // Active days: Dec 7..Dec 16 = 10 days.
        assert_eq!(heat.active_days, 10);
        assert_eq!(heat.logged_days, 9, "Dec 14 has zero progress");
        assert_eq!(heat.perfect_days, 1);
        let expected_avg = (1.0 + 0.5 + 7.0 * 0.25) / 9.0;
        assert!((heat.average_logged - expected_avg).abs() < 1e-5);
        let today_cell = &heat.columns[1][2];
        assert_eq!(today_cell.day, "2026-12-16");
        assert_eq!(today_cell.level, 4);
        let yesterday = &heat.columns[1][1];
        assert_eq!(yesterday.level, 2);
    }

    #[test]
    fn no_logs_means_zero_average_and_no_perfect_days() {
        let heat = fixed(date(2026, 12, 16), 8, 0.0);
        assert_eq!(heat.logged_days, 0);
        assert_eq!(heat.perfect_days, 0);
        assert_eq!(heat.average_logged, 0.0);
        assert!(heat.columns.iter().flatten().all(|cell| cell.level == 0));
    }

    #[test]
    fn month_labels_appear_on_the_first_column_of_each_new_month() {
        let today = date(2026, 12, 16);
        let heat = fixed(today, 16, 0.0);
        assert_eq!(heat.columns[0][0].day, "2026-08-31");
        let paused: Vec<(usize, &str)> = heat
            .month_labels
            .iter()
            .enumerate()
            .filter_map(|(index, label)| label.map(|l| (index, l)))
            .collect();
        assert_eq!(
            paused,
            vec![
                (0, "AUG"),
                (1, "SEP"),
                (5, "OCT"),
                (9, "NOV"),
                (14, "DEC")
            ]
        );
    }

    #[test]
    fn every_day_is_unique_and_in_chronological_order() {
        let heat = fixed(date(2026, 12, 16), 16, 0.5);
        let mut days: Vec<&str> = heat
            .columns
            .iter()
            .flat_map(|column| column.iter().map(|cell| cell.day.as_str()))
            .collect();
        assert_eq!(days.len(), 112);
        let sorted = {
            let mut copy = days.clone();
            copy.sort();
            copy
        };
        assert_eq!(days, sorted);
        days.dedup();
        assert_eq!(days.len(), 112);
    }
}
