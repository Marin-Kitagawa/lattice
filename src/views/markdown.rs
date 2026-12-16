//! A small, tidy Markdown renderer for task notes: headings, paragraphs,
//! bullet / numbered / task lists, quotes, fenced code blocks, rules and
//! inline **bold**, *italic*, ~~strike~~, `code` and [links](url).

use super::mentions::MentionInfo;
use super::syntax::{self, TokenKind};
use crate::icons;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, Default)]
struct InlineStyle {
    bold: bool,
    italic: bool,
    code: bool,
    link: bool,
    strike: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum ListKind {
    Bullet,
    Ordered,
    Task(bool),
}

struct ListItem {
    kind: ListKind,
    marker: String,
    text: String,
}

impl crate::state::Lattice {
    pub(crate) fn markdown_preview(
        &mut self,
        source: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let base = if brass { 12.2 } else { 12.6 };
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(if brass { 9. } else { 8. }))
            .w_full()
            .min_w(px(0.));

        if source.trim().is_empty() {
            return col
                .child(self.mono(
                    "NO NOTES YET · MARKDOWN LIVES HERE",
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ))
                .into_any_element();
        }

        let lines: Vec<&str> = source.lines().collect();
        let mut i = 0usize;
        while i < lines.len() {
            let raw = lines[i];
            let trimmed = raw.trim_end();
            if trimmed.trim().is_empty() {
                i += 1;
                continue;
            }
            let t = trimmed.trim_start();

            // fenced code block
            if let Some(fence) = fence_marker(t) {
                let lang = t[fence.len()..].trim().to_string();
                let mut code: Vec<String> = Vec::new();
                i += 1;
                while i < lines.len() {
                    let inner = lines[i].trim_start();
                    if inner.starts_with(fence) {
                        i += 1;
                        break;
                    }
                    code.push(lines[i].trim_end().to_string());
                    i += 1;
                }
                col = col.child(self.md_code_block(&lang, &code));
                continue;
            }

            // heading
            if let Some((level, text)) = heading_line(t) {
                let text = text.trim_end_matches('#').trim();
                let (size, family) = match level {
                    1 => (
                        if brass { 21. } else { 18. },
                        if brass { self.serif() } else { self.sans() },
                    ),
                    2 => (
                        if brass { 17. } else { 15.5 },
                        if brass { self.serif() } else { self.sans() },
                    ),
                    _ => (if brass { 13.6 } else { 13. }, self.sans()),
                };
                let mut block = div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .w_full()
                    .min_w(px(0.))
                    .pt(px(if level <= 2 { 3. } else { 1. }));
                if level <= 2 {
                    block = block.child(
                        div()
                            .w(px(18.))
                            .h(px(2.))
                            .mb(px(3.))
                            .rounded(px(1.))
                            .bg(a(pal.accent, 0.65)),
                    );
                }
                block = block.child(self.md_inline(
                    text,
                    size,
                    family,
                    c(pal.text),
                    FontWeight::SEMIBOLD,
                    false,
                    true,
                    window,
                    cx,
                ));
                col = col.child(block);
                i += 1;
                continue;
            }

            // horizontal rule
            if is_rule(t) {
                col = col.child(
                    div()
                        .w_full()
                        .h(px(1.))
                        .my(px(2.))
                        .bg(a(pal.line, 0.9)),
                );
                i += 1;
                continue;
            }

            // blockquote: gather consecutive > lines
            if t.starts_with('>') {
                let quote = t.strip_prefix('>').unwrap_or(t);
                let quote = quote.strip_prefix(' ').unwrap_or(quote).to_string();
                col = col.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .w_full()
                        .min_w(px(0.))
                        .border_l_1()
                        .border_color(a(pal.accent, 0.55))
                        .pl(px(11.))
                        .py(px(1.))
                        .child(self.md_inline(
                            &quote,
                            base,
                            self.serif(),
                            a(pal.text_2, 0.92),
                            FontWeight::NORMAL,
                            true,
                            false,
                            window,
                            cx,
                        )),
                );
                i += 1;
                continue;
            }

            // list group: consecutive bullet / numbered / task items
            if list_item(t).is_some() {
                let mut group = div()
                    .flex()
                    .flex_col()
                    .gap(px(if brass { 4.5 } else { 3.5 }))
                    .w_full()
                    .min_w(px(0.));
                while i < lines.len() {
                    let lt_raw = lines[i].trim_end();
                    if lt_raw.trim().is_empty() {
                        break;
                    }
                    let Some(item) = list_item(lt_raw.trim_start()) else {
                        break;
                    };
                    let indent = indent_width(lt_raw);
                    group = group.child(self.md_list_row(&item, indent, window, cx));
                    i += 1;
                }
                col = col.child(group);
                continue;
            }

            // paragraph: gather consecutive plain lines
            let mut para: Vec<&str> = Vec::new();
            while i < lines.len() {
                let pt = lines[i].trim();
                if pt.is_empty()
                    || heading_line(pt).is_some()
                    || fence_marker(pt).is_some()
                    || is_rule(pt)
                    || pt.starts_with('>')
                    || list_item(pt).is_some()
                {
                    break;
                }
                para.push(pt);
                i += 1;
            }
            let joined = para.join(" ");
            col = col.child(self.md_inline(
                &joined,
                base,
                self.sans(),
                c(pal.text_2),
                FontWeight::NORMAL,
                false,
                false,
                window,
                cx,
            ));
        }
        col.into_any_element()
    }

    fn md_list_row(
        &mut self,
        item: &ListItem,
        indent: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let level = (indent / 2).min(6);
        let marker: AnyElement = match item.kind {
            ListKind::Bullet => div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(14.))
                .child(
                    div()
                        .w(px(4.))
                        .h(px(4.))
                        .rounded(px(2.))
                        .bg(a(pal.text_3, 0.95)),
                )
                .into_any_element(),
            ListKind::Ordered => div()
                .flex()
                .items_center()
                .justify_end()
                .w(px(20.))
                .child(self.mono(format!("{}.", item.marker), if brass { 9.2 } else { 10. }, c(pal.text_3)))
                .into_any_element(),
            ListKind::Task(checked) => {
                let mut boxed = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(14.))
                    .h(px(14.))
                    .flex_shrink_0()
                    .rounded(px(if brass { 1. } else { 4. }))
                    .border_1()
                    .border_color(if checked {
                        c(pal.accent)
                    } else {
                        a(pal.text_3, 0.7)
                    })
                    .bg(if checked {
                        c(pal.accent)
                    } else {
                        a(0x000000, 0.0)
                    });
                if checked {
                    boxed = boxed.child(icons::icon("check", 8.0, c(pal.bg)));
                }
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(14.))
                    .child(boxed)
                    .into_any_element()
            }
        };
        let text_color = match item.kind {
            ListKind::Task(true) => c(pal.text_3),
            _ => c(pal.text_2),
        };
        div()
            .flex()
            .items_start()
            .gap(px(7.))
            .w_full()
            .min_w(px(0.))
            .pl(px(2. + level as f32 * 16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(if brass { 12.2 * 1.58 } else { 12.6 * 1.58 }))
                    .flex_shrink_0()
                    .child(marker),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(self.md_inline(
                        &item.text,
                        if brass { 12.2 } else { 12.6 },
                        self.sans(),
                        text_color,
                        FontWeight::NORMAL,
                        false,
                        false,
                        window,
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn md_code_block(&self, lang: &str, lines: &[String]) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let dedent = lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| indent_width(l))
            .min()
            .unwrap_or(0);
        let mut code_col = div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .p(px(if brass { 10. } else { 11. }))
            .w_full()
            .min_w(px(0.));
        let code_lines: Vec<String> = lines.iter().map(|l| strip_indent(l, dedent)).collect();
        let highlighted = if lang.trim().is_empty() {
            Vec::new()
        } else {
            syntax::highlight(&code_lines.join("\n"), lang)
        };
        let mono_size = if brass { 11.2 } else { 11.4 };
        let mono_height = if brass { 17.4 } else { 18. };
        for (line_idx, stripped) in code_lines.iter().enumerate() {
            let tokens = highlighted.get(line_idx);
            let line_el: AnyElement = if let Some(tokens) = tokens.filter(|t| !t.is_empty()) {
                let mut plain = String::new();
                let mut highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
                for (text, kind) in tokens {
                    let start = plain.len();
                    for ch in text.chars() {
                        match ch {
                            ' ' => plain.push('\u{00A0}'),
                            '\t' => plain.push_str("\u{00A0}\u{00A0}\u{00A0}\u{00A0}"),
                            other => plain.push(other),
                        }
                    }
                    let end = plain.len();
                    if *kind != TokenKind::Plain && end > start {
                        highlights.push((start..end, code_style(*kind, &pal, brass)));
                    }
                }
                if plain.is_empty() {
                    plain.push('\u{00A0}');
                }
                let mut line = div()
                    .w_full()
                    .min_w(px(0.))
                    .font_family(self.code_font())
                    .font_features(code_features())
                    .text_size(px(mono_size))
                    .line_height(px(mono_height))
                    .text_color(c(pal.text));
                if highlights.is_empty() {
                    line = line.child(plain);
                } else {
                    line = line.child(StyledText::new(plain).with_highlights(highlights));
                }
                line.into_any_element()
            } else {
                let display = if stripped.trim().is_empty() {
                    "\u{00A0}".to_string()
                } else {
                    preserve_indent(stripped)
                };
                div()
                    .w_full()
                    .min_w(px(0.))
                    .font_family(self.code_font())
                    .font_features(code_features())
                    .text_size(px(mono_size))
                    .line_height(px(mono_height))
                    .text_color(c(pal.text))
                    .child(display)
                    .into_any_element()
            };
            code_col = code_col.child(line_el);
        }
        let mut block = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .flex_shrink_0()
            .rounded(px(if brass { 2. } else { 9. }))
            .border_1()
            .border_color(a(pal.line, 0.95))
            .bg(if brass {
                a(0xFFFFFF, 0.035)
            } else {
                a(pal.text_3, 7.0 / 255.0)
            })
            .overflow_hidden();
        if !lang.is_empty() {
            block = block.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .px(px(11.))
                    .py(px(5.))
                    .border_b_1()
                    .border_color(a(pal.line, 0.7))
                    .bg(if brass {
                        a(0xFFFFFF, 0.02)
                    } else {
                        a(pal.text_3, 5.0 / 255.0)
                    })
                    .child(self.mono(
                        lang.to_uppercase(),
                        if brass { 6.6 } else { 7.4 },
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        "CODE",
                        if brass { 6.0 } else { 7.0 },
                        a(pal.text_3, 0.75),
                    )),
            );
        }
        block.child(code_col).into_any_element()
    }

    fn md_inline(
        &mut self,
        text: &str,
        size: f32,
        family: SharedString,
        color: Hsla,
        weight: FontWeight,
        italic: bool,
        heading: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.text_has_mentions(text) {
            return self.md_flow(
                text, size, family, color, weight, italic, heading, false, window, cx,
            );
        }
        let base = self.md_inline_base(text, size, family, color, weight, italic, heading);
        base
    }

    fn md_inline_base(
        &self,
        text: &str,
        size: f32,
        family: SharedString,
        color: Hsla,
        weight: FontWeight,
        italic: bool,
        heading: bool,
    ) -> AnyElement {
        let pal = self.pal();
        let pieces = parse_inline(text);
        let mut plain = String::new();
        let mut highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
        let mut code_ranges: Vec<(std::ops::Range<usize>, SharedString)> = Vec::new();
        for (chunk, st) in pieces {
            if chunk.is_empty() {
                continue;
            }
            let start = plain.len();
            plain.push_str(&chunk);
            let end = plain.len();
            let mut hs = HighlightStyle::default();
            let mut styled = false;
            if st.bold || heading {
                hs.font_weight = Some(FontWeight::SEMIBOLD);
                hs.color = Some(c(pal.text));
                styled = true;
            }
            if st.italic || italic {
                hs.font_style = Some(FontStyle::Italic);
                if italic {
                    hs.color = Some(color);
                }
                styled = true;
            }
            if st.code {
                hs.background_color = Some(a(pal.text_3, 0.12));
                hs.color = Some(c(pal.text));
                code_ranges.push((start..end, self.code_font()));
                styled = true;
            }
            if st.link {
                hs.color = Some(c(pal.accent));
                hs.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(a(pal.accent, 0.8)),
                    wavy: false,
                });
                styled = true;
            }
            if st.strike {
                hs.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(c(pal.text_3)),
                });
                styled = true;
            }
            if styled {
                highlights.push((start..end, hs));
            }
        }

        let has_code = !code_ranges.is_empty();
        let mut base = div()
            .min_w(px(0.))
            .font_family(family)
            .when(has_code, |d| d.font_features(code_features()))
            .text_size(px(size))
            .line_height(px(size * 1.58))
            .font_weight(weight)
            .text_color(color);
        if italic {
            base = base.italic();
        }
        if plain.is_empty() {
            return base.into_any_element();
        }
        if highlights.is_empty() {
            return base.child(plain).into_any_element();
        }
        let mut styled = StyledText::new(plain).with_highlights(highlights);
        if !code_ranges.is_empty() {
            styled = styled.with_font_family_overrides(code_ranges);
        }
        base.child(styled).into_any_element()
    }

    /// Inline Markdown + mentions for a task title (no block layout).
    pub(crate) fn markdown_title(
        &mut self,
        text: &str,
        size: f32,
        color: Hsla,
        weight: FontWeight,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.md_inline(
            text,
            size,
            self.sans(),
            color,
            weight,
            false,
            false,
            window,
            cx,
        )
    }

    /// Struck-through title used for settled tasks: regular words and inline
    /// code get a line through them, mention pills stay clean.
    pub(crate) fn markdown_title_struck(
        &mut self,
        text: &str,
        size: f32,
        color: Hsla,
        weight: FontWeight,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.md_flow(
            text,
            size,
            self.sans(),
            color,
            weight,
            false,
            false,
            true,
            window,
            cx,
        )
    }

    pub(crate) fn text_has_mentions(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        let mut i = 0usize;
        let mut in_code = false;
        while i < n {
            let ch = chars[i];
            if ch == '`' {
                in_code = !in_code;
                i += 1;
                continue;
            }
            if !in_code
                && ch == '@'
                && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'))
            {
                let mut j = i + 1;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '-' || chars[j] == '_') {
                    j += 1;
                }
                let token: String = chars[i + 1..j].iter().collect();
                if self.resolve_mention_token(&token).is_some() {
                    return true;
                }
                i = j.max(i + 1);
                continue;
            }
            i += 1;
        }
        false
    }

    fn flow_segments(&self, chunk: &str) -> Vec<FlowSegment> {
        let chars: Vec<char> = chunk.chars().collect();
        let n = chars.len();
        let mut out: Vec<FlowSegment> = Vec::new();
        let mut buf = String::new();
        let mut i = 0usize;
        while i < n {
            let ch = chars[i];
            if ch == '\\' && i + 1 < n {
                buf.push(ch);
                buf.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if ch == '@' && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_')) {
                let mut j = i + 1;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '-' || chars[j] == '_') {
                    j += 1;
                }
                let token: String = chars[i + 1..j].iter().collect();
                if let Some(info) = self.resolve_mention_token(&token) {
                    if !buf.is_empty() {
                        out.push(FlowSegment::Text(std::mem::take(&mut buf)));
                    }
                    out.push(FlowSegment::Mention(info));
                    i = j;
                    continue;
                }
            }
            buf.push(ch);
            i += 1;
        }
        if !buf.is_empty() {
            out.push(FlowSegment::Text(buf));
        }
        out
    }

    fn md_flow(
        &mut self,
        text: &str,
        size: f32,
        family: SharedString,
        color: Hsla,
        weight: FontWeight,
        italic: bool,
        heading: bool,
        force_strike: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pieces = parse_inline(text);
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .min_w(px(0.));
        let mut pending_space = false;
        for (chunk, st) in pieces {
            if chunk.is_empty() {
                continue;
            }
            if st.code {
                let txt = chunk.trim();
                if txt.is_empty() {
                    pending_space = true;
                    continue;
                }
                if pending_space {
                    row = row.child(flow_spacer(size));
                }
                row = row.child(self.flow_token(
                    txt,
                    st,
                    size,
                    family.clone(),
                    color,
                    weight,
                    italic,
                    heading,
                    force_strike,
                ));
                pending_space = false;
                continue;
            }
            for seg in self.flow_segments(&chunk) {
                match seg {
                    FlowSegment::Text(part) => {
                        let mut word = String::new();
                        let mut word_space = false;
                        for ch in part.chars() {
                            if ch.is_whitespace() {
                                if !word.is_empty() {
                                    if word_space {
                                        row = row.child(flow_spacer(size));
                                    }
                                    row = row.child(self.flow_token(
                                        &word,
                                        st,
                                        size,
                                        family.clone(),
                                        color,
                                        weight,
                                        italic,
                                        heading,
                                        force_strike,
                                    ));
                                    word.clear();
                                }
                                pending_space = true;
                            } else {
                                if word.is_empty() {
                                    word_space = pending_space;
                                }
                                word.push(ch);
                            }
                        }
                        if !word.is_empty() {
                            if word_space {
                                row = row.child(flow_spacer(size));
                            }
                            row = row.child(self.flow_token(
                                &word,
                                st,
                                size,
                                family.clone(),
                                color,
                                weight,
                                italic,
                                heading,
                                force_strike,
                            ));
                            pending_space = false;
                        }
                    }
                    FlowSegment::Mention(info) => {
                        if pending_space {
                            row = row.child(flow_spacer(size));
                        }
                        row = row.child(self.mention_pill(&info, window, cx));
                        pending_space = false;
                    }
                }
            }
        }
        row.into_any_element()
    }

    fn flow_token(
        &self,
        text: &str,
        st: InlineStyle,
        size: f32,
        family: SharedString,
        color: Hsla,
        weight: FontWeight,
        italic: bool,
        heading: bool,
        force_strike: bool,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let font_size = if st.code { (size - 1.0).max(9.0) } else { size };
        let mut text_color = color;
        if st.bold || heading {
            text_color = c(pal.text);
        }
        if st.code {
            text_color = c(pal.text);
        }
        if st.link {
            text_color = c(pal.accent);
        }
        let mut el = div()
            .flex_shrink_0()
            .font_family(if st.code {
                self.code_font()
            } else {
                family
            })
            .text_size(px(font_size))
            .line_height(px(font_size * 1.58))
            .text_color(text_color)
            .font_weight(if st.bold || heading || weight == FontWeight::SEMIBOLD {
                FontWeight::SEMIBOLD
            } else {
                weight
            });
        if st.italic || italic {
            el = el.italic();
        }
        if st.strike || force_strike {
            el = el.line_through();
        }
        if st.code {
            el = el
                .font_features(code_features())
                .px(px(4.))
                .py(px(0.5))
                .rounded(px(if brass { 1. } else { 4. }))
                .bg(a(pal.text_3, 0.12));
        }
        if st.link {
            el = el.border_b_1().border_color(a(pal.accent, 0.55));
        }
        el.child(text.to_string()).into_any_element()
    }
}

enum FlowSegment {
    Text(String),
    Mention(MentionInfo),
}

fn code_features() -> FontFeatures {
    FontFeatures(std::sync::Arc::new(vec![
        ("calt".to_string(), 1),
        ("liga".to_string(), 1),
    ]))
}

fn flow_spacer(size: f32) -> AnyElement {
    div()
        .w(px(size * 0.30))
        .h(px(1.))
        .flex_shrink_0()
        .into_any_element()
}

fn code_style(kind: TokenKind, pal: &crate::theme::Palette, _brass: bool) -> HighlightStyle {
    let mut hs = HighlightStyle::default();
    match kind {
        TokenKind::Keyword => {
            hs.color = Some(c(pal.accent));
            hs.font_weight = Some(FontWeight::MEDIUM);
        }
        TokenKind::Control => {
            hs.color = Some(c(pal.accent));
        }
        TokenKind::Type => {
            hs.color = Some(c(pal.teal));
        }
        TokenKind::Literal => {
            hs.color = Some(c(pal.plum));
        }
        TokenKind::String => {
            hs.color = Some(c(pal.olive));
        }
        TokenKind::Number => {
            hs.color = Some(c(pal.rose));
        }
        TokenKind::Comment => {
            hs.color = Some(c(pal.text_3));
            hs.font_style = Some(FontStyle::Italic);
        }
        TokenKind::Function => {
            hs.color = Some(c(pal.blue));
        }
        TokenKind::Macro => {
            hs.color = Some(c(pal.plum));
        }
        TokenKind::Property => {
            hs.color = Some(c(pal.blue));
        }
        TokenKind::Tag => {
            hs.color = Some(c(pal.accent));
        }
        TokenKind::Operator => {
            hs.color = Some(c(pal.text_2));
        }
        TokenKind::Punctuation => {
            hs.color = Some(c(pal.text_3));
        }
        TokenKind::Variable => {
            hs.color = Some(c(pal.rose));
        }
        TokenKind::Plain => {}
    }
    hs
}

/// Inline Markdown stripped to plain text (used for mention labels and toasts).
pub(crate) fn strip_markdown_inline(text: &str) -> String {
    parse_inline(text)
        .into_iter()
        .map(|(chunk, _)| chunk)
        .collect::<Vec<_>>()
        .join("")
        .replace('\n', " ")
}

fn parse_inline(line: &str) -> Vec<(String, InlineStyle)> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<(String, InlineStyle)> = Vec::new();
    let mut buf = String::new();
    let mut style = InlineStyle::default();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if ch == '`' {
            flush_span(&mut out, &mut buf, style);
            style.code = !style.code;
            i += 1;
            continue;
        }
        if !style.code {
            if ch == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
                flush_span(&mut out, &mut buf, style);
                style.bold = !style.bold;
                i += 2;
                continue;
            }
            if ch == '~' && i + 1 < chars.len() && chars[i + 1] == '~' {
                flush_span(&mut out, &mut buf, style);
                style.strike = !style.strike;
                i += 2;
                continue;
            }
            if ch == '*' || ch == '_' {
                let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
                let next_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
                if ch == '_' && prev_alnum && next_alnum {
                    buf.push(ch);
                    i += 1;
                    continue;
                }
                flush_span(&mut out, &mut buf, style);
                style.italic = !style.italic;
                i += 1;
                continue;
            }
            if ch == '[' {
                if let Some(rel_close) = chars[i + 1..].iter().position(|&x| x == ']') {
                    let close = i + 1 + rel_close;
                    if close + 1 < chars.len() && chars[close + 1] == '(' {
                        if let Some(rel_end) = chars[close + 2..].iter().position(|&x| x == ')') {
                            let end = close + 2 + rel_end;
                            let label: String = chars[i + 1..close].iter().collect();
                            flush_span(&mut out, &mut buf, style);
                            let mut link_style = style;
                            link_style.link = true;
                            if !label.is_empty() {
                                out.push((label, link_style));
                            }
                            i = end + 1;
                            continue;
                        }
                    }
                }
            }
        }
        buf.push(ch);
        i += 1;
    }
    flush_span(&mut out, &mut buf, style);
    out
}

fn flush_span(out: &mut Vec<(String, InlineStyle)>, buf: &mut String, style: InlineStyle) {
    if !buf.is_empty() {
        out.push((std::mem::take(buf), style));
    }
}

fn fence_marker(t: &str) -> Option<&'static str> {
    if t.starts_with("```") {
        Some("```")
    } else if t.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

fn heading_line(t: &str) -> Option<(usize, &str)> {
    let hashes = t.chars().take_while(|&ch| ch == '#').count();
    if (1..=6).contains(&hashes) {
        let rest = &t[hashes..];
        if let Some(text) = rest.strip_prefix(' ') {
            return Some((hashes, text.trim()));
        }
    }
    None
}

fn is_rule(t: &str) -> bool {
    let trimmed: String = t.chars().filter(|ch| !ch.is_whitespace()).collect();
    if trimmed.len() < 3 {
        return false;
    }
    let first = trimmed.chars().next().unwrap();
    matches!(first, '-' | '*' | '_') && trimmed.chars().all(|ch| ch == first)
}

fn list_item(t: &str) -> Option<ListItem> {
    for prefix in ["- ", "* ", "+ "] {
        if let Some(rest) = t.strip_prefix(prefix) {
            if let Some(task) = rest.strip_prefix("[ ] ").or_else(|| rest.strip_prefix("[x] ")) {
                let checked = rest.starts_with("[x] ");
                return Some(ListItem {
                    kind: ListKind::Task(checked),
                    marker: String::new(),
                    text: task.to_string(),
                });
            }
            if let Some(task) = rest.strip_prefix("[X] ") {
                return Some(ListItem {
                    kind: ListKind::Task(true),
                    marker: String::new(),
                    text: task.to_string(),
                });
            }
            return Some(ListItem {
                kind: ListKind::Bullet,
                marker: String::new(),
                text: rest.trim_start().to_string(),
            });
        }
    }
    let digits = t.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits > 0 && digits <= 4 {
        let rest = &t[digits..];
        if let Some(text) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(ListItem {
                kind: ListKind::Ordered,
                marker: t[..digits].to_string(),
                text: text.trim_start().to_string(),
            });
        }
    }
    None
}

fn indent_width(line: &str) -> usize {
    let mut width = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => width += 1,
            '\t' => width += 4,
            _ => break,
        }
    }
    width
}

fn strip_indent(line: &str, amount: usize) -> String {
    let mut removed = 0usize;
    let mut idx = 0usize;
    for (byte_idx, ch) in line.char_indices() {
        if removed >= amount {
            idx = byte_idx;
            break;
        }
        match ch {
            ' ' => removed += 1,
            '\t' => removed += 4,
            _ => {
                idx = byte_idx;
                break;
            }
        }
        idx = byte_idx + ch.len_utf8();
    }
    line[idx..].to_string()
}

fn preserve_indent(line: &str) -> String {
    let leading: String = line.chars().take_while(|ch| *ch == ' ' || *ch == '\t').collect();
    let rest: String = line.chars().skip(leading.chars().count()).collect();
    let mut out = String::new();
    for ch in leading.chars() {
        match ch {
            ' ' => out.push('\u{00A0}'),
            '\t' => out.push_str("\u{00A0}\u{00A0}\u{00A0}\u{00A0}"),
            other => out.push(other),
        }
    }
    out.push_str(&rest);
    out
}
