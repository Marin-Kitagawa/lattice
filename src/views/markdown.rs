//! A deliberately small Markdown renderer for task notes: headings, bullets,
//! quotes, **bold**, *italic* and `code` — enough to read notes, no more.

use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl crate::state::Lattice {
    pub(crate) fn markdown_preview(&self, source: &str) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut col = div().flex().flex_col().gap(px(6.)).w_full();

        for raw in source.lines() {
            let line = raw.trim_end();
            if line.trim().is_empty() {
                col = col.child(div().h(px(4.)));
                continue;
            }

            if let Some(text) = line.strip_prefix("### ") {
                col = col.child(self.md_inline(text, if brass { 13. } else { 12.5 }, true, false));
                continue;
            }
            if let Some(text) = line.strip_prefix("## ") {
                col = col.child(self.md_inline(text, if brass { 15. } else { 14. }, true, false));
                continue;
            }
            if let Some(text) = line.strip_prefix("# ") {
                col = col.child(
                    div()
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .text_size(px(if brass { 20. } else { 17. }))
                        .text_color(c(pal.text))
                        .child(text.to_string()),
                );
                continue;
            }
            if let Some(text) = line
                .strip_prefix("- ")
                .or_else(|| line.strip_prefix("* "))
            {
                col = col.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(
                            div()
                                .mt(px(7.))
                                .w(px(3.))
                                .h(px(3.))
                                .rounded(px(1.5))
                                .bg(c(pal.text_3)),
                        )
                        .child(self.md_inline(text, if brass { 12. } else { 12.5 }, false, false)),
                );
                continue;
            }
            if let Some(text) = line.strip_prefix("> ") {
                col = col.child(
                    div()
                        .border_l_1()
                        .border_color(c(pal.accent_dim))
                        .pl(px(10.))
                        .child(self.md_inline(text, if brass { 12. } else { 12.5 }, false, true)),
                );
                continue;
            }
            col = col.child(self.md_inline(line, if brass { 12. } else { 12.5 }, false, false));
        }

        if source.trim().is_empty() {
            col = col.child(self.mono(
                "NO NOTES YET · MARKDOWN LIVES HERE",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        }
        col.into_any_element()
    }

    fn md_inline(&self, text: &str, size: f32, heading: bool, quote: bool) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let spans = inline_spans(text);
        let mut row = div().flex().flex_wrap().items_baseline();
        if spans.is_empty() {
            row = row.child(
                div()
                    .text_size(px(size))
                    .text_color(c(pal.text_2))
                    .child(text.to_string()),
            );
        }
        for (text, bold, italic, code) in spans {
            let mut span = div()
                .text_size(px(if code { size - 1. } else { size }))
                .line_height(px(size * 1.55))
                .text_color(if quote {
                    a(pal.text_2, 0.85)
                } else {
                    c(pal.text_2)
                })
                .child(text);
            if bold || heading {
                span = span.font_weight(FontWeight::SEMIBOLD).text_color(c(pal.text));
            }
            if italic || quote {
                span = span.font_family(self.serif()).italic();
            }
            if code {
                span = span
                    .font_family(self.mono_font())
                    .px(px(4.))
                    .rounded(px(if brass { 0. } else { 4. }))
                    .bg(a(pal.text_3, 0.10))
                    .text_color(c(pal.text));
            }
            row = row.child(span);
        }
        row.into_any_element()
    }
}

/// Split one line into (text, bold, italic, code) runs.
fn inline_spans(line: &str) -> Vec<(String, bool, bool, bool)> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut code = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '`' => {
                if !buf.is_empty() {
                    spans.push((std::mem::take(&mut buf), bold, italic, code));
                }
                code = !code;
            }
            '*' => {
                if chars.peek() == Some(&'*') {
                    chars.next();
                    if !buf.is_empty() {
                        spans.push((std::mem::take(&mut buf), bold, italic, code));
                    }
                    bold = !bold;
                } else {
                    if !buf.is_empty() {
                        spans.push((std::mem::take(&mut buf), bold, italic, code));
                    }
                    italic = !italic;
                }
            }
            _ => buf.push(ch),
        }
    }
    if !buf.is_empty() {
        spans.push((buf, bold, italic, code));
    }
    if spans.is_empty() {
        spans.push((line.to_string(), false, false, false));
    }
    spans
}
