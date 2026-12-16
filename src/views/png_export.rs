//! A small offline PNG infographic renderer for Insights (no GPU or browser).

use image::{Rgba, RgbaImage};

pub(crate) const PNG_W: u32 = 1040;
pub(crate) const PNG_H: u32 = 620;

pub(crate) struct InsightsPngData {
    pub bg: [u8; 4],
    pub surface: [u8; 4],
    pub line: [u8; 4],
    pub text: [u8; 4],
    pub muted: [u8; 4],
    pub accent: [u8; 4],
    pub olive: [u8; 4],
    pub teal: [u8; 4],
    pub blue: [u8; 4],
    pub plum: [u8; 4],
    pub tasks_total: usize,
    pub settled: usize,
    pub habits_done: usize,
    pub habits_total: usize,
    pub mood_avg: f32,
    pub week_rhythm: f32,
    pub statuses: Vec<(String, usize)>,
    pub mood_series: Vec<f32>,
    /// Heatmap levels per day: `u8::MAX` for inactive/future cells, else 0..=4.
    pub heatmap: Vec<Vec<u8>>,
}

pub(crate) fn rgba_from_hsla(h: f32, s: f32, l: f32, a: f32) -> [u8; 4] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let to = |v: f32| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    [to(r), to(g), to(b), (a.clamp(0.0, 1.0) * 255.0).round() as u8]
}

fn rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: [u8; 4]) {
    for py in y..(y + h).min(img.height()) {
        for px in x..(x + w).min(img.width()) {
            img.put_pixel(px, py, Rgba(color));
        }
    }
}

fn glyph(ch: char) -> Option<&'static str> {
    Some(match ch.to_ascii_uppercase() {
        'A' => "010/101/111/101/101",
        'B' => "110/101/110/101/110",
        'C' => "011/100/100/100/011",
        'D' => "110/101/101/101/110",
        'E' => "111/100/110/100/111",
        'F' => "111/100/110/100/100",
        'G' => "011/100/101/101/011",
        'H' => "101/101/111/101/101",
        'I' => "111/010/010/010/111",
        'J' => "001/001/001/101/010",
        'K' => "101/101/110/101/101",
        'L' => "100/100/100/100/111",
        'M' => "101/111/111/101/101",
        'N' => "101/111/111/111/101",
        'O' => "010/101/101/101/010",
        'P' => "110/101/110/100/100",
        'Q' => "010/101/101/111/011",
        'R' => "110/101/110/101/101",
        'S' => "011/100/010/001/110",
        'T' => "111/010/010/010/010",
        'U' => "101/101/101/101/111",
        'V' => "101/101/101/101/010",
        'W' => "101/101/111/111/101",
        'X' => "101/101/010/101/101",
        'Y' => "101/101/010/010/010",
        'Z' => "111/001/010/100/111",
        '0' => "111/101/101/101/111",
        '1' => "010/110/010/010/111",
        '2' => "110/001/010/100/111",
        '3' => "110/001/010/001/110",
        '4' => "101/101/111/001/001",
        '5' => "111/100/110/001/110",
        '6' => "011/100/111/101/111",
        '7' => "111/001/010/010/010",
        '8' => "111/101/111/101/111",
        '9' => "111/101/111/001/110",
        '%' => "101/001/010/100/101",
        '.' => "000/000/000/000/010",
        ',' => "000/000/000/010/100",
        '-' => "000/000/111/000/000",
        '+' => "000/010/111/010/000",
        '/' => "001/001/010/100/100",
        ':' => "000/010/000/010/000",
        '!' => "010/010/010/000/010",
        _ => return None,
    })
}

fn text(img: &mut RgbaImage, mut x: u32, y: u32, value: &str, scale: u32, color: [u8; 4]) {
    for ch in value.chars() {
        if ch == ' ' {
            x += 4 * scale;
            continue;
        }
        let Some(rows) = glyph(ch) else {
            x += 4 * scale;
            continue;
        };
        for (ry, row) in rows.split('/').enumerate() {
            for (rx, bit) in row.chars().enumerate() {
                if bit == '1' {
                    rect(img, x + rx as u32 * scale, y + ry as u32 * scale, scale, scale, color);
                }
            }
        }
        x += 4 * scale;
    }
}

pub(crate) fn text_width(value: &str, scale: u32) -> u32 {
    value.chars().count() as u32 * 4 * scale
}

pub(crate) fn render_insights_png(data: &InsightsPngData) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(PNG_W, PNG_H, Rgba(data.bg));
    let pad = 36u32;
    let card = |img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32| {
        rect(img, x, y, w, h, data.surface);
        rect(img, x, y, w, 1, data.line);
        rect(img, x, y + h - 1, w, 1, data.line);
        rect(img, x, y, 1, h, data.line);
        rect(img, x + w - 1, y, 1, h, data.line);
    };
    text(&mut img, pad, 28, "LATTICE INSIGHTS", 3, data.text);
    text(
        &mut img,
        pad,
        54,
        &format!("V{}  ·  THE SHAPE OF YOUR DAYS", env!("CARGO_PKG_VERSION")),
        1,
        data.muted,
    );

    let pct = |n: usize, d: usize| {
        if d == 0 {
            0.0
        } else {
            n as f32 / d as f32 * 100.0
        }
    };
    let tiles = [
        ("SETTLED", format!("{:.0}%", pct(data.settled, data.tasks_total)), data.olive),
        (
            "HABITS",
            format!("{:.0}%", pct(data.habits_done, data.habits_total)),
            data.accent,
        ),
        ("MOOD", format!("{:.1}", data.mood_avg), data.blue),
        ("RHYTHM", format!("{:.0}%", data.week_rhythm * 100.0), data.plum),
    ];
    let tile_w = (PNG_W - pad * 2 - 3 * 14) / 4;
    for (index, (label, value, tone)) in tiles.iter().enumerate() {
        let x = pad + index as u32 * (tile_w + 14);
        card(&mut img, x, 82, tile_w, 86);
        rect(&mut img, x, 82, tile_w, 4, *tone);
        text(&mut img, x + 14, 98, label, 1, data.muted);
        text(&mut img, x + 14, 116, value, 3, data.text);
    }

    // status bars (top 10)
    let left = pad;
    let top = 190;
    let left_w = 430;
    card(&mut img, left, top, left_w, 310);
    text(&mut img, left + 16, top + 14, "EVERY STATUS, COUNTED", 2, data.text);
    let max_count = data.statuses.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
    for (index, (label, count)) in data.statuses.iter().take(10).enumerate() {
        let y = top + 52 + index as u32 * 24;
        text(&mut img, left + 16, y, label, 1, data.muted);
        let bar_x = left + 136;
        let bar_max = left_w - 136 - 56;
        let w = ((*count as f32 / max_count as f32) * bar_max as f32) as u32;
        rect(&mut img, bar_x, y + 4, bar_max, 7, data.line);
        let tone = match index % 4 {
            0 => data.accent,
            1 => data.teal,
            2 => data.olive,
            _ => data.plum,
        };
        rect(&mut img, bar_x, y + 4, w, 7, tone);
        text(&mut img, left + left_w - 40, y, &count.to_string(), 1, data.text);
    }

    // mood curve
    let right = left + left_w + 16;
    let right_w = PNG_W - pad - right;
    card(&mut img, right, top, right_w, 310);
    text(&mut img, right + 16, top + 14, "THIRTY DAYS OF FEELING", 2, data.text);
    let chart_x = right + 22;
    let chart_y = top + 56;
    let chart_w = right_w - 44;
    let chart_h = 220;
    for line in 0..=3 {
        let y = chart_y + line * chart_h / 3;
        rect(&mut img, chart_x, y, chart_w, 1, data.line);
    }
    let series = &data.mood_series;
    if series.len() >= 2 {
        let points: Vec<(u32, u32)> = series
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let x = chart_x + (index as f32 / (series.len() - 1) as f32 * chart_w as f32) as u32;
                let norm = ((value.clamp(1.0, 6.0) - 1.0) / 5.0).clamp(0.0, 1.0);
                (x, chart_y + chart_h - (norm * chart_h as f32) as u32)
            })
            .collect();
        for pair in points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            let steps = (x1.saturating_sub(x0)).max(1);
            for s in 0..=steps {
                let x = x0 + s;
                let t = if x1 > x0 { (x - x0) as f32 / (x1 - x0) as f32 } else { 0.0 };
                let y = y0 as f32 + (y1 as f32 - y0 as f32) * t;
                rect(&mut img, x, y.round() as u32, 2, 2, data.accent);
            }
        }
    }
    text(
        &mut img,
        right + 16,
        top + 286,
        &format!("AVG {:.1} / 6  ·  LAST 30 DAYS", data.mood_avg),
        1,
        data.muted,
    );

    // habit heatmap
    let heat_y = 516;
    card(&mut img, pad, heat_y, PNG_W - pad * 2, 2 + 21 * 7 + 2);
    text(&mut img, pad + 14, heat_y + 6, "HABIT HEATMAP", 1, data.muted);
    let cell = 12u32;
    let gap = 2u32;
    let grid_x = pad + 14;
    let grid_y = heat_y + 23;
    let cols = data.heatmap.len().min(40) as u32;
    for (ci, column) in data.heatmap.iter().take(40).enumerate() {
        for (ri, level) in column.iter().enumerate() {
            let x = grid_x + ci as u32 * (cell + gap);
            let y = grid_y + ri as u32 * (cell + gap);
            let mix = |t: f32| -> [u8; 4] {
                [
                    (data.accent[0] as f32 * t + data.surface[0] as f32 * (1.0 - t)) as u8,
                    (data.accent[1] as f32 * t + data.surface[1] as f32 * (1.0 - t)) as u8,
                    (data.accent[2] as f32 * t + data.surface[2] as f32 * (1.0 - t)) as u8,
                    255,
                ]
            };
            let color = match *level {
                255 => data.surface,
                0 => data.line,
                1 => mix(0.25),
                2 => mix(0.45),
                3 => mix(0.70),
                _ => data.accent,
            };
            rect(&mut img, x, y, cell, cell, color);
        }
    }
    if cols > 0 {
        let legend_x = grid_x + cols * (cell + gap) + 12;
        text(&mut img, legend_x, grid_y, "LESS", 1, data.muted);
        let mix = |t: f32| -> [u8; 4] {
            [
                (data.accent[0] as f32 * t + data.surface[0] as f32 * (1.0 - t)) as u8,
                (data.accent[1] as f32 * t + data.surface[1] as f32 * (1.0 - t)) as u8,
                (data.accent[2] as f32 * t + data.surface[2] as f32 * (1.0 - t)) as u8,
                255,
            ]
        };
        for (index, color) in [mix(0.25), mix(0.45), mix(0.70), data.accent]
            .into_iter()
            .enumerate()
        {
            rect(&mut img, legend_x + 30 + index as u32 * 18, grid_y, 12, 12, color);
        }
        text(&mut img, legend_x + 110, grid_y, "MORE", 1, data.muted);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::{render_insights_png, text_width, InsightsPngData, PNG_H, PNG_W};

    fn sample() -> InsightsPngData {
        InsightsPngData {
            bg: [248, 244, 239, 255],
            surface: [255, 252, 248, 255],
            line: [220, 210, 201, 255],
            text: [40, 32, 28, 255],
            muted: [140, 128, 120, 255],
            accent: [168, 82, 51, 255],
            olive: [122, 132, 80, 255],
            teal: [95, 131, 152, 255],
            blue: [100, 120, 160, 255],
            plum: [140, 90, 130, 255],
            tasks_total: 20,
            settled: 12,
            habits_done: 2,
            habits_total: 12,
            mood_avg: 3.6,
            week_rhythm: 0.1,
            statuses: vec![("done".to_string(), 12), ("to-do".to_string(), 5)],
            mood_series: vec![3.0, 3.6, 4.0, 3.4, 4.2, 3.8],
            heatmap: vec![vec![0, 1, 2, 3, 4, 0, 1]; 8],
        }
    }

    #[test]
    fn render_has_expected_dimensions_and_background() {
        let img = render_insights_png(&sample());
        assert_eq!(img.dimensions(), (PNG_W, PNG_H));
        assert_eq!(img.get_pixel(0, 0).0, [248, 244, 239, 255]);
        let accent_pixels = img
            .pixels()
            .filter(|p| p.0 == [168, 82, 51, 255])
            .count();
        assert!(accent_pixels > 50, "accent bars/curve should be drawn");
    }

    #[test]
    fn empty_data_still_renders_a_valid_image() {
        let mut data = sample();
        data.tasks_total = 0;
        data.statuses.clear();
        data.mood_series.clear();
        data.heatmap.clear();
        let img = render_insights_png(&data);
        assert_eq!(img.dimensions(), (PNG_W, PNG_H));
        assert!(img.pixels().any(|p| p.0 == [255, 252, 248, 255]));
    }

    #[test]
    fn text_width_scales_by_cells() {
        assert_eq!(text_width("AB", 2), 16);
        assert_eq!(text_width("", 3), 0);
    }
}
