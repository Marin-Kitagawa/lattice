//! CSV export for Insights. The file is written to `exports/` beside the
//! database and copied to the clipboard; the formatting is pure and testable.

use chrono::Local;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::state::*;

#[derive(Clone, Debug)]
pub(crate) struct HabitExportRow {
    pub name: String,
    pub mode: String,
    pub target: String,
    pub week_pct: f32,
    pub kept_days: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct MoodExportRow {
    pub day: String,
    pub ts: String,
    pub mood: String,
    pub score: f64,
    pub note: String,
}

#[derive(Clone, Debug)]
pub(crate) struct InsightsExport {
    pub generated: String,
    pub account: String,
    pub tasks_total: usize,
    pub tasks_settled: usize,
    pub tasks_open: usize,
    pub settled_pct: f32,
    pub habits_done_today: usize,
    pub habits_total: usize,
    pub habits_today_pct: f32,
    pub mood_avg_30: f32,
    pub week_rhythm_pct: f32,
    pub rhythm_days: usize,
    pub status_counts: Vec<(String, usize)>,
    pub habits: Vec<HabitExportRow>,
    pub moods: Vec<MoodExportRow>,
}

/// Standard CSV field escaping: quote fields containing a comma, quote or
/// newline, and double embedded quotes.
pub(crate) fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn row(fields: &[String]) -> String {
    let mut line = fields
        .iter()
        .map(|field| csv_escape(field))
        .collect::<Vec<_>>()
        .join(",");
    line.push_str("\r\n");
    line
}

fn header(fields: &[&str]) -> String {
    let owned: Vec<String> = fields.iter().map(|f| (*f).to_string()).collect();
    row(&owned)
}

fn value_row(label: &str, value: String) -> String {
    row(&[label.to_string(), value])
}

/// Build the full CSV document. Sections are separated by one blank line.
pub(crate) fn build_insights_csv(data: &InsightsExport) -> String {
    let mut out = String::new();
    out.push_str(&row(&[
        "Lattice insights".to_string(),
        data.generated.clone(),
    ]));
    out.push_str(&value_row("Account", data.account.clone()));
    out.push_str("\r\n");

    out.push_str(&header(&["Metric", "Value"]));
    out.push_str(&value_row("Tasks total", data.tasks_total.to_string()));
    out.push_str(&value_row("Tasks settled", data.tasks_settled.to_string()));
    out.push_str(&value_row("Tasks open", data.tasks_open.to_string()));
    out.push_str(&value_row(
        "Settled ratio %",
        format!("{:.1}", data.settled_pct),
    ));
    out.push_str(&value_row(
        "Habits done today",
        format!("{} of {}", data.habits_done_today, data.habits_total),
    ));
    out.push_str(&value_row(
        "Habits today %",
        format!("{:.1}", data.habits_today_pct),
    ));
    out.push_str(&value_row(
        "Mood average (30 days)",
        format!("{:.2}", data.mood_avg_30),
    ));
    out.push_str(&value_row(
        "Week rhythm %",
        format!("{:.1}", data.week_rhythm_pct),
    ));
    out.push_str(&value_row(
        "Days with a check-in (30 days)",
        data.rhythm_days.to_string(),
    ));
    out.push_str("\r\n");

    out.push_str(&header(&["Status", "Count"]));
    for (status, count) in &data.status_counts {
        out.push_str(&value_row(status, count.to_string()));
    }
    out.push_str("\r\n");

    out.push_str(&header(&["Habit", "Mode", "Target", "7-day %", "Days kept"]));
    for habit in &data.habits {
        out.push_str(&row(&[
            habit.name.clone(),
            habit.mode.clone(),
            habit.target.clone(),
            format!("{:.1}", habit.week_pct),
            habit.kept_days.to_string(),
        ]));
    }
    out.push_str("\r\n");

    out.push_str(&header(&["Day", "Timestamp", "Mood", "Score", "Note"]));
    for mood in &data.moods {
        out.push_str(&row(&[
            mood.day.clone(),
            mood.ts.clone(),
            mood.mood.clone(),
            format!("{:.1}", mood.score),
            mood.note.clone(),
        ]));
    }
    out
}

impl Lattice {
    /// Write `exports/lattice-insights-YYYYMMDD-HHMMSS.csv`, copy the same CSV
    /// to the clipboard, and confirm both in a toast.
    pub(crate) fn export_insights_csv(&mut self, cx: &mut Context<Self>) {
        let now = Local::now();
        let total = self.tasks.len();
        let settled = self.settled_count();
        let open = total.saturating_sub(settled);
        let mood_total = self.root_habit_count();
        let habits_done = self.habits_done_today();
        let generated = now.format("%Y-%m-%d %H:%M:%S").to_string();
        let account = self
            .account
            .as_ref()
            .map(|account| account.name.clone())
            .unwrap_or_else(|| "Signed out".to_string());

        let status_counts = self
            .status_counts()
            .into_iter()
            .map(|(status, count)| (status.label().to_string(), count))
            .collect();
        let habits = self
            .root_habits()
            .into_iter()
            .map(|habit| {
                let target = if habit.mode == "checklist" {
                    format!(
                        "{} items",
                        trim_number(self.habit_day_goal_value(habit.id))
                    )
                } else if habit.mode == "boolean" {
                    "yes / no".to_string()
                } else {
                    format!("{} {}", trim_number(habit.goal), habit.unit)
                };
                HabitExportRow {
                    name: habit.name.clone(),
                    mode: habit.mode.clone(),
                    target,
                    week_pct: self.habit_rate(habit.id) * 100.0,
                    kept_days: self.habit_days_kept(habit.id),
                }
            })
            .collect();
        let horizon = (now.date_naive() - chrono::Duration::days(29))
            .format("%Y-%m-%d")
            .to_string();
        let moods = self
            .moods
            .iter()
            .filter(|mood| mood.day.as_str() >= horizon.as_str())
            .map(|mood| {
                let def = crate::views::mood_def(&mood.key);
                MoodExportRow {
                    day: mood.day.clone(),
                    ts: mood.ts.clone(),
                    mood: def.label.to_string(),
                    score: def.score,
                    note: mood.note.clone(),
                }
            })
            .collect();

        let data = InsightsExport {
            generated,
            account,
            tasks_total: total,
            tasks_settled: settled,
            tasks_open: open,
            settled_pct: if total > 0 {
                settled as f32 / total as f32 * 100.0
            } else {
                0.0
            },
            habits_done_today: habits_done,
            habits_total: mood_total,
            habits_today_pct: if mood_total > 0 {
                habits_done as f32 / mood_total as f32 * 100.0
            } else {
                0.0
            },
            mood_avg_30: self.mood_avg(30),
            week_rhythm_pct: self.week_rhythm() * 100.0,
            rhythm_days: self.rhythm_days(),
            status_counts,
            habits,
            moods,
        };

        let csv = build_insights_csv(&data);
        let dir = self.db.exports_dir();
        let stamp = now.format("%Y%m%d-%H%M%S").to_string();
        let write_result = std::fs::create_dir_all(&dir).and_then(|_| {
            let mut name = format!("lattice-insights-{stamp}.csv");
            let mut suffix = 1;
            while dir.join(&name).exists() {
                name = format!("lattice-insights-{stamp}-{suffix}.csv");
                suffix += 1;
            }
            std::fs::write(dir.join(&name), csv.as_bytes())?;
            Ok(name)
        });
        match write_result {
            Ok(name) => {
                cx.write_to_clipboard(ClipboardItem::new_string(csv));
                self.flash(
                    format!("Exported insights · exports/{name} · copied to clipboard"),
                    cx,
                );
            }
            Err(err) => self.flash(format!("Could not export insights: {err}"), cx),
        }
        cx.notify();
    }
}

fn trim_number(value: f64) -> String {
    if (value - value.round()).abs() < 0.000_001 {
        format!("{:.0}", value)
    } else {
        format!("{:.2}", value)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct MoodJournalRow {
    pub day: String,
    pub ts: String,
    pub mood: String,
    pub score: f64,
    pub tags: Vec<String>,
    pub note: String,
}

pub(crate) fn build_mood_journal_csv(rows: &[MoodJournalRow]) -> String {
    let mut out = header(&["Day", "Timestamp", "Mood", "Score", "Tags", "Note"]);
    for row in rows {
        out.push_str(&super::export::row(&[
            row.day.clone(),
            row.ts.clone(),
            row.mood.clone(),
            format!("{:.1}", row.score),
            row.tags.iter().map(|tag| format!("#{tag}")).collect::<Vec<_>>().join(" "),
            row.note.clone(),
        ]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        build_insights_csv, csv_escape, HabitExportRow, InsightsExport, MoodExportRow,
    };

    fn sample() -> InsightsExport {
        InsightsExport {
            generated: "2026-12-16 14:30:00".to_string(),
            account: "Astraea Valentina".to_string(),
            tasks_total: 20,
            tasks_settled: 12,
            tasks_open: 8,
            settled_pct: 60.0,
            habits_done_today: 2,
            habits_total: 12,
            habits_today_pct: 16.7,
            mood_avg_30: 3.6,
            week_rhythm_pct: 9.5,
            rhythm_days: 2,
            status_counts: vec![
                ("to-do".to_string(), 5),
                ("done".to_string(), 12),
                ("\"custom\", status".to_string(), 1),
            ],
            habits: vec![
                HabitExportRow {
                    name: "Read".to_string(),
                    mode: "checklist".to_string(),
                    target: "3 items".to_string(),
                    week_pct: 14.3,
                    kept_days: 1,
                },
                HabitExportRow {
                    name: "Walk, outside".to_string(),
                    mode: "quantity".to_string(),
                    target: "14000 steps".to_string(),
                    week_pct: 9.5,
                    kept_days: 0,
                },
            ],
            moods: vec![MoodExportRow {
                day: "2026-12-16".to_string(),
                ts: "2026-12-16 09:05:00".to_string(),
                mood: "Calm".to_string(),
                score: 4.0,
                note: "Slow morning, \"good\" coffee".to_string(),
            }],
        }
    }

    #[test]
    fn plain_fields_are_not_quoted() {
        assert_eq!(csv_escape("Read"), "Read");
        assert_eq!(csv_escape("2026-12-16"), "2026-12-16");
        assert_eq!(csv_escape(""), "");
    }

    #[test]
    fn commas_and_newlines_are_quoted() {
        assert_eq!(csv_escape("Walk, outside"), "\"Walk, outside\"");
        assert_eq!(csv_escape("line one\nline two"), "\"line one\nline two\"");
        assert_eq!(csv_escape("crlf\r\nnext"), "\"crlf\r\nnext\"");
    }

    #[test]
    fn quotes_are_doubled_inside_quoted_fields() {
        assert_eq!(csv_escape("He said \"hi\""), "\"He said \"\"hi\"\"\"");
        assert_eq!(csv_escape("a\",b"), "\"a\"\",b\"");
    }

    #[test]
    fn document_uses_crlf_and_has_every_section() {
        let csv = build_insights_csv(&sample());
        assert!(csv.contains("\r\n"));
        for section in [
            "Lattice insights,2026-12-16 14:30:00",
            "Account,Astraea Valentina",
            "Metric,Value",
            "Tasks total,20",
            "Tasks settled,12",
            "Tasks open,8",
            "Settled ratio %,60.0",
            "Habits done today,2 of 12",
            "Habits today %,16.7",
            "Mood average (30 days),3.60",
            "Week rhythm %,9.5",
            "Days with a check-in (30 days),2",
            "Status,Count",
            "to-do,5",
            "done,12",
            "Habit,Mode,Target,7-day %,Days kept",
            "Day,Timestamp,Mood,Score,Note",
        ] {
            assert!(csv.contains(section), "missing {section:?} in\n{csv}");
        }
        // No bare LF: every newline belongs to a CRLF pair.
        let bytes = csv.as_bytes();
        for index in 0..bytes.len() {
            if bytes[index] == b'\n' {
                assert!(index > 0 && bytes[index - 1] == b'\r', "bare LF at {index}");
            }
        }
    }

    #[test]
    fn special_characters_in_statuses_habits_and_notes_survive() {
        let csv = build_insights_csv(&sample());
        assert!(csv.contains("\"\"\"custom\"\", status\",1\r\n"));
        assert!(csv.contains("\"Walk, outside\",quantity,14000 steps,9.5,0\r\n"));
        assert!(csv.contains("2026-12-16,2026-12-16 09:05:00,Calm,4.0,\"Slow morning, \"\"good\"\" coffee\"\r\n"));
    }

    #[test]
    fn empty_ledgers_still_export_all_headers() {
        let data = InsightsExport {
            generated: "2026-12-16 00:00:00".to_string(),
            account: "".to_string(),
            tasks_total: 0,
            tasks_settled: 0,
            tasks_open: 0,
            settled_pct: 0.0,
            habits_done_today: 0,
            habits_total: 0,
            habits_today_pct: 0.0,
            mood_avg_30: 0.0,
            week_rhythm_pct: 0.0,
            rhythm_days: 0,
            status_counts: Vec::new(),
            habits: Vec::new(),
            moods: Vec::new(),
        };
        let csv = build_insights_csv(&data);
        assert!(csv.contains("Settled ratio %,0.0\r\n"));
        assert!(csv.contains("Status,Count\r\n\r\nHabit,Mode,Target,7-day %,Days kept\r\n\r\nDay,Timestamp,Mood,Score,Note\r\n"));
    }

    #[test]
    fn each_data_row_appears_once_and_in_order() {
        let csv = build_insights_csv(&sample());
        assert_eq!(csv.matches("Read,checklist,3 items,14.3,1").count(), 1);
        assert_eq!(
            csv.matches("Walk, outside,quantity,14000 steps,9.5,0")
                .count(),
            0
        );
        assert_eq!(
            csv.matches("\"Walk, outside\",quantity,14000 steps,9.5,0")
                .count(),
            1
        );
        let read_pos = csv.find("Read,checklist").unwrap();
        let walk_pos = csv.find("\"Walk, outside\"").unwrap();
        assert!(read_pos < walk_pos);
    }

    #[test]
    fn mood_journal_csv_exports_tags_and_escapes_notes() {
        let rows = vec![super::MoodJournalRow {
            day: "2026-12-16".to_string(),
            ts: "2026-12-16 09:05:00".to_string(),
            mood: "Calm".to_string(),
            score: 4.0,
            tags: vec!["calm".to_string(), "work".to_string()],
            note: "Slow morning #calm #work, \"good\" coffee".to_string(),
        }];
        let csv = super::build_mood_journal_csv(&rows);
        assert!(csv.starts_with("Day,Timestamp,Mood,Score,Tags,Note\r\n"));
        assert!(csv.contains("2026-12-16,2026-12-16 09:05:00,Calm,4.0,#calm #work,\"Slow morning #calm #work, \"\"good\"\" coffee\"\r\n"));
    }

    #[test]
    fn empty_mood_journal_is_header_only() {
        let csv = super::build_mood_journal_csv(&[]);
        assert_eq!(csv, "Day,Timestamp,Mood,Score,Tags,Note\r\n");
    }
}
