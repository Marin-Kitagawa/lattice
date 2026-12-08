//! Hand-painted canvas charts. No chart library: every primitive is drawn with
//! GPUI's quad and path painters so the curves match each skin exactly.

use gpui_kit::prelude::*;
use crate::theme::a;
use gpui_kit::*;

fn px_f(v: Pixels) -> f32 {
    v.as_f32()
}

/// A single-value progress ring.
pub fn ring(size_px: f32, thickness: f32, pct: f32, track: Hsla, fill: Hsla) -> Div {
    let pct = pct.clamp(0.0, 1.0);
    let mut cv = canvas(
            move |_, _, _| (),
            move |bounds, _, window, _| {
                let cx = px_f(bounds.origin.x) + px_f(bounds.size.width) / 2.0;
                let cy = px_f(bounds.origin.y) + px_f(bounds.size.height) / 2.0;
                let r = (px_f(bounds.size.width) - thickness) / 2.0;

                if let Some(path) = arc_path(cx, cy, r, -90.0, 359.9, thickness) {
                    window.paint_path(path, track);
                }
                if pct > 0.001 {
                    if let Some(path) = arc_path(cx, cy, r, -90.0, pct * 360.0, thickness) {
                        window.paint_path(path, fill);
                    }
                }
            },
        );
    cv.style().size = SizeRefinement {
        width: Some(Length::from(px(size_px))),
        height: Some(Length::from(px(size_px))),
    };
    div().w(px(size_px)).h(px(size_px)).child(cv)
}

/// A multi-segment donut. Segments are `(color, weight)`.
pub fn donut(size_px: f32, thickness: f32, segs: Vec<(Hsla, f32)>, track: Hsla) -> Div {
    let mut cv = canvas(
            move |_, _, _| (),
            move |bounds, _, window, _| {
                let cx = px_f(bounds.origin.x) + px_f(bounds.size.width) / 2.0;
                let cy = px_f(bounds.origin.y) + px_f(bounds.size.height) / 2.0;
                let r = (px_f(bounds.size.width) - thickness) / 2.0;

                if let Some(path) = arc_path(cx, cy, r, -90.0, 359.9, thickness) {
                    window.paint_path(path, track);
                }

                let total: f32 = segs.iter().map(|(_, w)| *w).sum();
                if total <= 0.0 {
                    return;
                }
                let mut angle = -90.0f32;
                let gap = if segs.len() > 1 { 2.0 } else { 0.0 };
                for (color, weight) in &segs {
                    let sweep = (weight / total) * 360.0 - gap;
                    if sweep > 0.2 {
                        if let Some(path) = arc_path(cx, cy, r, angle + gap / 2.0, sweep, thickness)
                        {
                            window.paint_path(path, *color);
                        }
                    }
                    angle += (weight / total) * 360.0;
                }
            },
        );
    cv.style().size = SizeRefinement {
        width: Some(Length::from(px(size_px))),
        height: Some(Length::from(px(size_px))),
    };
    div().w(px(size_px)).h(px(size_px)).child(cv)
}

fn arc_path(cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32, width: f32) -> Option<Path> {
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + sweep_deg).to_radians();
    let p0 = point(px(cx + r * a0.cos()), px(cy + r * a0.sin()));
    let p1 = point(px(cx + r * a1.cos()), px(cy + r * a1.sin()));
    let mut builder = PathBuilder::stroke(px(width));
    builder.move_to(p0);
    builder.arc_to(
        point(px(r), px(r)),
        px(0.0),
        sweep_deg.abs() > 180.0,
        sweep_deg > 0.0,
        p1,
    );
    builder.build().ok()
}

/// Vertical bars, bottom aligned, one optional highlighted column.
pub fn bars(
    values: Vec<f32>,
    height: f32,
    base: Hsla,
    hot: Hsla,
    highlight: Option<usize>,
    radius: f32,
) -> Div {
    let mut cv = canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| {
            let n = values.len();
            if n == 0 {
                return;
            }
            let gap = 6.0f32;
            let total_w = px_f(bounds.size.width);
            let bar_w = ((total_w - gap * (n as f32 - 1.0)) / n as f32).max(1.0);
            let max = values.iter().cloned().fold(0.0f32, f32::max).max(1.0);
            let h = px_f(bounds.size.height);
            let ox = px_f(bounds.origin.x);
            let oy = px_f(bounds.origin.y);

            for (i, v) in values.iter().enumerate() {
                let bh = ((v / max) * h).max(3.0);
                let x = ox + i as f32 * (bar_w + gap);
                let y = oy + h - bh;
                let color = if Some(i) == highlight { hot } else { base };
                let b = Bounds {
                    origin: point(px(x), px(y)),
                    size: size(px(bar_w), px(bh)),
                };
                window.paint_quad(quad(
                    b,
                    Corners::all(px(radius)),
                    color,
                    Edges::all(px(0.)),
                    a(0x000000, 0.0),
                    BorderStyle::Solid,
                ));
            }
        },
    );
    cv.style().size = SizeRefinement {
        width: Some(Length::Definite(relative(1.0))),
        height: Some(Length::from(px(height))),
    };
    div().w_full().h(px(height)).child(cv)
}

/// A smooth-ish area/line chart with a faint baseline grid.
pub fn area(
    values: Vec<f32>,
    height: f32,
    stroke: Hsla,
    wash: Hsla,
    grid: Hsla,
    dot: Option<usize>,
    dot_color: Hsla,
) -> Div {
    let mut cv = canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| {
            let n = values.len();
            if n == 0 {
                return;
            }
            let w = px_f(bounds.size.width);
            let h = px_f(bounds.size.height);
            let ox = px_f(bounds.origin.x);
            let oy = px_f(bounds.origin.y);

            // baseline grid
            for i in 0..3 {
                let y = oy + h * (i as f32 / 2.0);
                let b = Bounds {
                    origin: point(px(ox), px(y)),
                    size: size(px(w), px(1.0)),
                };
                window.paint_quad(fill(b, grid));
            }

            let max = values.iter().cloned().fold(f32::MIN, f32::max).max(1.0);
            let min = values.iter().cloned().fold(f32::MAX, f32::min).min(0.0);
            let span = (max - min).max(1.0);
            let step = if n > 1 { w / (n as f32 - 1.0) } else { w };
            let pt = |i: usize, v: f32| -> (f32, f32) {
                (
                    ox + i as f32 * step,
                    oy + h - ((v - min) / span) * (h - 10.0) - 5.0,
                )
            };

            // filled area
            let mut area_b = PathBuilder::fill();
            let (x0, y0) = pt(0, values[0]);
            area_b.move_to(point(px(x0), px(oy + h)));
            area_b.line_to(point(px(x0), px(y0)));
            for i in 1..n {
                let (x, y) = pt(i, values[i]);
                let (px_prev, py_prev) = pt(i - 1, values[i - 1]);
                let mid = (px_prev + x) / 2.0;
                area_b.cubic_bezier_to(
                    point(px(x), px(y)),
                    point(px(mid), px(py_prev)),
                    point(px(mid), px(y)),
                );
            }
            area_b.line_to(point(px(ox + w), px(oy + h)));
            area_b.close();
            if let Ok(path) = area_b.build() {
                window.paint_path(path, wash);
            }

            // stroke
            let mut line_b = PathBuilder::stroke(px(2.0));
            line_b.move_to(point(px(x0), px(y0)));
            for i in 1..n {
                let (x, y) = pt(i, values[i]);
                let (px_prev, py_prev) = pt(i - 1, values[i - 1]);
                let mid = (px_prev + x) / 2.0;
                line_b.cubic_bezier_to(
                    point(px(x), px(y)),
                    point(px(mid), px(py_prev)),
                    point(px(mid), px(y)),
                );
            }
            if let Ok(path) = line_b.build() {
                window.paint_path(path, stroke);
            }

            if let Some(i) = dot {
                if i < n {
                    let (x, y) = pt(i, values[i]);
                    let b = Bounds {
                        origin: point(px(x - 3.5), px(y - 3.5)),
                        size: size(px(7.0), px(7.0)),
                    };
                    window.paint_quad(quad(
                        b,
                        Corners::all(px(3.5)),
                        dot_color,
                        Edges::all(px(0.)),
                        a(0x000000, 0.0),
                        BorderStyle::Solid,
                    ));
                }
            }
        },
    );
    cv.style().size = SizeRefinement {
        width: Some(Length::Definite(relative(1.0))),
        height: Some(Length::from(px(height))),
    };
    div().w_full().h(px(height)).child(cv)
}
