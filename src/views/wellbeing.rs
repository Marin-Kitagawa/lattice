//! Wellbeing helpers: grace-averaged habit rates and mood-journal tags.

/// Average completion after dropping up to `grace` lowest days. At least one
/// day is always kept so a grace allowance can never erase the whole average.
pub(crate) fn grace_average(ratios: &[f32], grace: usize) -> f32 {
    if ratios.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f32> = ratios.iter().map(|r| r.clamp(0.0, 1.0)).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let drop = grace.min(sorted.len().saturating_sub(1));
    let kept = &sorted[drop..];
    if kept.is_empty() {
        0.0
    } else {
        kept.iter().sum::<f32>() / kept.len() as f32
    }
}

/// Hashtags written anywhere in a journal note: `#work`, `#Deep_Work`,
/// lower-cased, deduplicated and sorted. A bare `#` is ignored.
pub(crate) fn extract_mood_tags(note: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, tags: &mut Vec<String>| {
        let body = current.strip_prefix('#').unwrap_or(current.as_str());
        let tag = body
            .trim_matches(|c| c == '_' || c == '-')
            .to_lowercase();
        if !tag.is_empty() && !tags.contains(&tag) {
            tags.push(tag);
        }
        current.clear();
    };
    for ch in note.chars() {
        if ch == '#' {
            flush(&mut current, &mut tags);
            current.push('#');
        } else if current.starts_with('#') && (ch.is_alphanumeric() || ch == '_' || ch == '-') {
            current.push(ch);
        } else {
            flush(&mut current, &mut tags);
        }
    }
    flush(&mut current, &mut tags);
    let mut out: Vec<String> = tags;
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::{extract_mood_tags, grace_average};

    #[test]
    fn zero_grace_is_a_plain_average() {
        assert!((grace_average(&[1.0, 0.5, 0.0], 0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn grace_drops_the_lowest_days() {
        let week = [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0];
        assert!((grace_average(&week, 1) - 5.0 / 6.0).abs() < 1e-6);
        assert!((grace_average(&week, 2) - 1.0).abs() < 1e-6);
        let partial = [1.0, 1.0, 0.6, 0.0];
        // Drop 0.0 -> leave 1.0, 1.0, 0.6 => 2.6 / 3.
        assert!((grace_average(&partial, 1) - 2.6 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn grace_never_drops_every_day() {
        assert_eq!(grace_average(&[0.0, 0.0, 0.0], 9), 0.0);
        assert!((grace_average(&[0.0, 0.5], 9) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn empty_and_out_of_range_ratios_are_safe() {
        assert_eq!(grace_average(&[], 2), 0.0);
        assert!((grace_average(&[-1.0, 2.0, 0.5], 0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn mood_tags_are_extracted_normalised_and_deduplicated() {
        let tags = extract_mood_tags("Long walk #Calm #work, then #work again #deep_work!");
        assert_eq!(
            tags,
            vec!["calm".to_string(), "deep_work".to_string(), "work".to_string()]
        );
        assert!(extract_mood_tags("no tags here").is_empty());
        assert!(extract_mood_tags("# alone ### and #-").is_empty());
        assert_eq!(extract_mood_tags("#café #日本"), vec!["café".to_string(), "日本".to_string()]);
    }
}
