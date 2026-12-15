//! A small, consistent text editor used by every field in Lattice.
//!
//! It keeps the existing draft strings in `Lattice` as the single source of
//! truth while providing the editing behaviour people expect: wrapped text
//! confined to its box, a real caret with selection, Ctrl/Cmd+A/C/X/V, undo,
//! word/line navigation, wrapping-aware Up/Down, mouse click and drag
//! placement, double-click word selection and Tab / Shift+Tab ordering.

use crate::state::Lattice;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub(crate) struct EditState {
    pub cursor: usize,
    pub anchor: usize,
    pub undo: Vec<(String, usize, usize)>,
    pub redo: Vec<(String, usize, usize)>,
}

impl EditState {
    fn normalize(&mut self, text: &str) {
        self.cursor = clamp_boundary(text, self.cursor);
        self.anchor = clamp_boundary(text, self.anchor);
    }

    fn selection(&self) -> (usize, usize) {
        if self.anchor <= self.cursor {
            (self.anchor, self.cursor)
        } else {
            (self.cursor, self.anchor)
        }
    }

    fn set_cursor(&mut self, pos: usize, extend: bool) {
        if extend {
            self.cursor = pos;
        } else {
            self.cursor = pos;
            self.anchor = pos;
        }
    }

    fn select(&mut self, start: usize, end: usize) {
        self.anchor = start;
        self.cursor = end;
    }
}

fn clamp_boundary(text: &str, mut byte: usize) -> usize {
    byte = byte.min(text.len());
    while byte > 0 && !text.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

fn prev_boundary(text: &str, byte: usize) -> usize {
    let mut i = byte.min(text.len());
    if i == 0 {
        return 0;
    }
    i -= 1;
    while i > 0 && !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn next_boundary(text: &str, byte: usize) -> usize {
    let mut i = byte.min(text.len());
    if i >= text.len() {
        return text.len();
    }
    i += 1;
    while i < text.len() && !text.is_char_boundary(i) {
        i += 1;
    }
    i
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn prev_word(text: &str, byte: usize) -> usize {
    let mut i = prev_boundary(text, byte);
    while i > 0 {
        let Some(ch) = text[i..].chars().next() else { break };
        if is_word_char(ch) {
            break;
        }
        i = prev_boundary(text, i);
    }
    while i > 0 {
        let prev = prev_boundary(text, i);
        let Some(ch) = text[prev..i].chars().next() else { break };
        if !is_word_char(ch) {
            break;
        }
        i = prev;
    }
    i
}

fn next_word(text: &str, byte: usize) -> usize {
    let mut i = byte.min(text.len());
    while i < text.len() {
        let Some(ch) = text[i..].chars().next() else { break };
        if is_word_char(ch) {
            break;
        }
        i += ch.len_utf8();
    }
    while i < text.len() {
        let Some(ch) = text[i..].chars().next() else { break };
        if !is_word_char(ch) {
            break;
        }
        i += ch.len_utf8();
    }
    i
}

#[derive(Clone, Debug)]
pub(crate) struct VisualLine {
    pub start: usize,
    pub end: usize,
    pub boundaries: Vec<(usize, f32)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TextMetrics {
    pub bounds: Option<Bounds<Pixels>>,
    pub lines: Vec<VisualLine>,
    pub line_height: f32,
    pub first_line: usize,
    pub rows: usize,
    pub scroll_x: f32,
    pub single_line: bool,
}

impl TextMetrics {
    fn line_for(&self, offset: usize) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let mut chosen = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if offset >= line.start && offset <= line.end {
                chosen = i;
                if offset < line.end {
                    break;
                }
                // Prefer the next visual line at a soft-wrap boundary, but stay
                // on the current line at a real newline or the end of the text.
                let next_starts_here = self
                    .lines
                    .get(i + 1)
                    .map(|next| next.start == offset && next.start == line.end)
                    .unwrap_or(false);
                let next_is_contiguous = self
                    .lines
                    .get(i + 1)
                    .map(|next| next.start == line.end && next.start == offset)
                    .unwrap_or(false);
                if next_starts_here || next_is_contiguous {
                    continue;
                }
                break;
            }
        }
        chosen
    }

    fn x_in_line(&self, line_index: usize, offset: usize) -> f32 {
        let Some(line) = self.lines.get(line_index) else {
            return 0.0;
        };
        let local = offset.clamp(line.start, line.end);
        let mut best = 0.0;
        let mut best_dist = usize::MAX;
        for (byte, x) in &line.boundaries {
            let dist = byte.abs_diff(local);
            if dist < best_dist {
                best_dist = dist;
                best = *x;
            }
        }
        best
    }

    fn closest_offset(&self, line_index: usize, x: f32) -> usize {
        let Some(line) = self.lines.get(line_index) else {
            return 0;
        };
        let mut best = line.start;
        let mut best_dist = f32::INFINITY;
        for (byte, bx) in &line.boundaries {
            let dist = (bx - x).abs();
            if dist < best_dist {
                best_dist = dist;
                best = *byte;
            }
        }
        best
    }
}

struct ShapedVisual {
    start: usize,
    end: usize,
    shaped: Option<ShapedLine>,
    boundaries: Vec<(usize, f32)>,
    width: f32,
}

struct PaintData {
    lines: Vec<ShapedVisual>,
    placeholder: Option<ShapedLine>,
    placeholder_text: String,
    placeholder_len: usize,
    family: SharedString,
    size: f32,
    weight: FontWeight,
    italic: bool,
    line_height: f32,
    color: Hsla,
    placeholder_color: Hsla,
    accent: Hsla,
    selection_color: Hsla,
    focused: bool,
    first_line: usize,
    rows: usize,
    cursor: usize,
    selection: Option<(usize, usize)>,
    scroll_x: f32,
    single_line: bool,
    metrics: Rc<RefCell<TextMetrics>>,
    bounds: Bounds<Pixels>,
}

pub(crate) struct TextField {
    pub key: String,
    pub value: String,
    pub placeholder: String,
    pub handle: FocusHandle,
    pub focused: bool,
    pub family: SharedString,
    pub size: f32,
    pub weight: FontWeight,
    pub italic: bool,
    pub color: Hsla,
    pub placeholder_color: Hsla,
    pub accent: Hsla,
    pub selection_color: Hsla,
    pub single_line: bool,
    pub rows: usize,
    pub secret: bool,
    pub filter: Option<fn(char) -> bool>,
    pub max_chars: Option<usize>,
}

impl TextField {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        key: impl Into<String>,
        value: impl Into<String>,
        placeholder: impl Into<String>,
        handle: FocusHandle,
        focused: bool,
        family: SharedString,
        size: f32,
        color: Hsla,
        placeholder_color: Hsla,
        accent: Hsla,
        selection_color: Hsla,
    ) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            placeholder: placeholder.into(),
            handle,
            focused,
            family,
            size,
            weight: FontWeight::NORMAL,
            italic: false,
            color,
            placeholder_color,
            accent,
            selection_color,
            single_line: true,
            rows: 1,
            secret: false,
            filter: None,
            max_chars: None,
        }
    }

    pub(crate) fn multiline(mut self, rows: usize) -> Self {
        self.single_line = false;
        self.rows = rows.max(1);
        self
    }

    pub(crate) fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }

    pub(crate) fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub(crate) fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    pub(crate) fn filter(mut self, filter: fn(char) -> bool) -> Self {
        self.filter = Some(filter);
        self
    }

    pub(crate) fn max_chars(mut self, max: usize) -> Self {
        self.max_chars = Some(max);
        self
    }
}

pub(crate) struct TextCallbacks {
    change: Box<dyn Fn(&mut Lattice, String)>,
    enter: Option<Box<dyn Fn(&mut Lattice, &mut Window, &mut Context<Lattice>)>>,
    escape: Option<Box<dyn Fn(&mut Lattice, &mut Window, &mut Context<Lattice>)>>,
    tab: Option<Box<dyn Fn(&mut Lattice, bool, &mut Window, &mut Context<Lattice>)>>,
    blur: Option<Box<dyn Fn(&mut Lattice, &mut Window, &mut Context<Lattice>)>>,
}

impl TextCallbacks {
    pub(crate) fn change(f: impl Fn(&mut Lattice, String) + 'static) -> Self {
        Self {
            change: Box::new(f),
            enter: None,
            escape: None,
            tab: None,
            blur: None,
        }
    }

    pub(crate) fn on_enter(
        mut self,
        f: impl Fn(&mut Lattice, &mut Window, &mut Context<Lattice>) + 'static,
    ) -> Self {
        self.enter = Some(Box::new(f));
        self
    }

    pub(crate) fn on_escape(
        mut self,
        f: impl Fn(&mut Lattice, &mut Window, &mut Context<Lattice>) + 'static,
    ) -> Self {
        self.escape = Some(Box::new(f));
        self
    }

    pub(crate) fn on_tab(
        mut self,
        f: impl Fn(&mut Lattice, bool, &mut Window, &mut Context<Lattice>) + 'static,
    ) -> Self {
        self.tab = Some(Box::new(f));
        self
    }

    pub(crate) fn on_blur(
        mut self,
        f: impl Fn(&mut Lattice, &mut Window, &mut Context<Lattice>) + 'static,
    ) -> Self {
        self.blur = Some(Box::new(f));
        self
    }
}

enum KeyOutcome {
    Handled,
    Enter,
    Escape,
    Tab { backward: bool },
}

fn push_undo(text: &str, state: &mut EditState) {
    state.undo.push((text.to_string(), state.cursor, state.anchor));
    if state.undo.len() > 100 {
        state.undo.remove(0);
    }
    state.redo.clear();
}

fn replace_range(text: &mut String, state: &mut EditState, start: usize, end: usize, insert: &str) {
    let mut out = String::with_capacity(text.len() + insert.len());
    out.push_str(&text[..start]);
    out.push_str(insert);
    out.push_str(&text[end..]);
    *text = out;
    state.cursor = start + insert.len();
    state.anchor = state.cursor;
}

fn insert_text(
    text: &mut String,
    state: &mut EditState,
    insert: &str,
    single_line: bool,
    filter: Option<fn(char) -> bool>,
    max_chars: Option<usize>,
) -> bool {
    let mut clean = String::new();
    for ch in insert.chars() {
        if single_line && (ch == '\n' || ch == '\r' || ch == '\t') {
            continue;
        }
        if ch.is_control() && ch != '\n' && ch != '\t' {
            continue;
        }
        if let Some(filter) = filter {
            if !filter(ch) {
                continue;
            }
        }
        clean.push(ch);
    }
    if clean.is_empty() {
        return false;
    }
    let (sel_start, sel_end) = state.selection();
    if let Some(max) = max_chars {
        let current_chars = text.chars().count();
        let removed_chars = text[sel_start..sel_end].chars().count();
        let incoming_chars = clean.chars().count();
        if current_chars - removed_chars + incoming_chars > max {
            let room = max.saturating_sub(current_chars - removed_chars);
            clean = clean.chars().take(room).collect();
            if clean.is_empty() {
                return false;
            }
        }
    }
    push_undo(text, state);
    replace_range(text, state, sel_start, sel_end, &clean);
    true
}

fn delete_backward(text: &mut String, state: &mut EditState, word: bool) -> bool {
    let (sel_start, sel_end) = state.selection();
    if sel_start != sel_end {
        push_undo(text, state);
        replace_range(text, state, sel_start, sel_end, "");
        return true;
    }
    if state.cursor == 0 {
        return false;
    }
    let start = if word {
        prev_word(text, state.cursor)
    } else {
        prev_boundary(text, state.cursor)
    };
    push_undo(text, state);
    replace_range(text, state, start, state.cursor, "");
    true
}

fn delete_forward(text: &mut String, state: &mut EditState, word: bool) -> bool {
    let (sel_start, sel_end) = state.selection();
    if sel_start != sel_end {
        push_undo(text, state);
        replace_range(text, state, sel_start, sel_end, "");
        return true;
    }
    if state.cursor >= text.len() {
        return false;
    }
    let end = if word {
        next_word(text, state.cursor)
    } else {
        next_boundary(text, state.cursor)
    };
    push_undo(text, state);
    replace_range(text, state, state.cursor, end, "");
    true
}

fn handle_key(
    text: &mut String,
    state: &mut EditState,
    ev: &KeyDownEvent,
    cx: &mut App,
    single_line: bool,
    filter: Option<fn(char) -> bool>,
    max_chars: Option<usize>,
    metrics: &TextMetrics,
) -> KeyOutcome {
    state.normalize(text);
    let key = ev.keystroke.key.to_lowercase();
    let command = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
    let shift = ev.keystroke.modifiers.shift;
    let alt = ev.keystroke.modifiers.alt;

    if key == "escape" {
        return KeyOutcome::Escape;
    }
    if key == "tab" {
        return KeyOutcome::Tab { backward: shift };
    }

    if command && !alt {
        match key.as_str() {
            "a" => {
                state.select(0, text.len());
                return KeyOutcome::Handled;
            }
            "c" => {
                let (s, e) = state.selection();
                if s != e {
                    cx.write_to_clipboard(ClipboardItem::new_string(text[s..e].to_string()));
                }
                return KeyOutcome::Handled;
            }
            "x" => {
                let (s, e) = state.selection();
                if s != e {
                    cx.write_to_clipboard(ClipboardItem::new_string(text[s..e].to_string()));
                    push_undo(text, state);
                    replace_range(text, state, s, e, "");
                }
                return KeyOutcome::Handled;
            }
            "v" => {
                if let Some(paste) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    let paste = if single_line {
                        paste.replace(['\r', '\n', '\t'], " ")
                    } else {
                        paste.replace("\r\n", "\n").replace('\r', "\n")
                    };
                    insert_text(text, state, &paste, single_line, filter, max_chars);
                }
                return KeyOutcome::Handled;
            }
            "z" => {
                if shift {
                    if let Some((old, cursor, anchor)) = state.redo.pop() {
                        state.undo.push((text.clone(), state.cursor, state.anchor));
                        *text = old;
                        state.cursor = clamp_boundary(text, cursor);
                        state.anchor = clamp_boundary(text, anchor);
                    }
                } else if let Some((old, cursor, anchor)) = state.undo.pop() {
                    state.redo.push((text.clone(), state.cursor, state.anchor));
                    *text = old;
                    state.cursor = clamp_boundary(text, cursor);
                    state.anchor = clamp_boundary(text, anchor);
                }
                return KeyOutcome::Handled;
            }
            "y" => {
                if let Some((old, cursor, anchor)) = state.redo.pop() {
                    state.undo.push((text.clone(), state.cursor, state.anchor));
                    *text = old;
                    state.cursor = clamp_boundary(text, cursor);
                    state.anchor = clamp_boundary(text, anchor);
                }
                return KeyOutcome::Handled;
            }
            "backspace" => {
                delete_backward(text, state, true);
                return KeyOutcome::Handled;
            }
            "delete" => {
                delete_forward(text, state, true);
                return KeyOutcome::Handled;
            }
            "left" => {
                let pos = prev_word(text, state.cursor);
                state.set_cursor(pos, shift);
                return KeyOutcome::Handled;
            }
            "right" => {
                let pos = next_word(text, state.cursor);
                state.set_cursor(pos, shift);
                return KeyOutcome::Handled;
            }
            "home" => {
                state.set_cursor(0, shift);
                return KeyOutcome::Handled;
            }
            "end" => {
                state.set_cursor(text.len(), shift);
                return KeyOutcome::Handled;
            }
            _ => {
                if key.chars().count() == 1 {
                    return KeyOutcome::Handled;
                }
            }
        }
    }

    match key.as_str() {
        "enter" => {
            if single_line {
                return KeyOutcome::Enter;
            }
            insert_text(text, state, "\n", false, None, max_chars);
            return KeyOutcome::Handled;
        }
        "backspace" => {
            delete_backward(text, state, false);
            return KeyOutcome::Handled;
        }
        "delete" => {
            delete_forward(text, state, false);
            return KeyOutcome::Handled;
        }
        "left" if alt => {
            let pos = prev_word(text, state.cursor);
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "right" if alt => {
            let pos = next_word(text, state.cursor);
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "left" => {
            let pos = prev_boundary(text, state.cursor);
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "right" => {
            let pos = next_boundary(text, state.cursor);
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "home" => {
            let pos = if single_line {
                0
            } else {
                let line_idx = metrics.line_for(state.cursor);
                metrics
                    .lines
                    .get(line_idx)
                    .map(|line| line.start)
                    .unwrap_or(0)
            };
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "end" => {
            let pos = if single_line {
                text.len()
            } else {
                let line_idx = metrics.line_for(state.cursor);
                metrics
                    .lines
                    .get(line_idx)
                    .map(|line| line.end)
                    .unwrap_or(text.len())
            };
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "up" | "down" if !single_line && !metrics.lines.is_empty() => {
            let line_idx = metrics.line_for(state.cursor);
            let x = metrics.x_in_line(line_idx, state.cursor);
            let target = if key == "up" {
                line_idx.saturating_sub(1)
            } else {
                (line_idx + 1).min(metrics.lines.len() - 1)
            };
            let pos = metrics.closest_offset(target, x);
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        "up" | "down" if single_line => {
            let pos = if key == "up" { 0 } else { text.len() };
            state.set_cursor(pos, shift);
            return KeyOutcome::Handled;
        }
        _ => {}
    }

    if command || alt {
        return KeyOutcome::Handled;
    }
    if let Some(ch) = &ev.keystroke.key_char {
        if !ch.chars().any(|c| c.is_control()) {
            insert_text(text, state, ch, single_line, filter, max_chars);
        }
    }
    KeyOutcome::Handled
}

fn hit_test(text: &str, metrics: &TextMetrics, x: f32, y: f32, click_count: usize) -> (usize, usize) {
    if metrics.lines.is_empty() {
        return (0, 0);
    }
    let row = (y / metrics.line_height.max(1.0)).floor().max(0.0) as usize;
    let row = row.min(metrics.rows.saturating_sub(1));
    let line_idx = (metrics.first_line + row).min(metrics.lines.len() - 1);
    let local_x = x + if metrics.single_line { metrics.scroll_x } else { 0.0 };
    let mut offset = metrics.closest_offset(line_idx, local_x);
    if click_count >= 3 {
        let line = &metrics.lines[line_idx];
        let (start, end) = (line.start, line.end);
        return (start, end);
    }
    if click_count == 2 {
        if offset < text.len() && !is_word_char(text[offset..].chars().next().unwrap_or(' ')) {
            offset = next_boundary(text, offset);
        }
        let mut start = offset;
        while start > 0 {
            let prev = prev_boundary(text, start);
            let Some(ch) = text[prev..start].chars().next() else { break };
            if !is_word_char(ch) {
                break;
            }
            start = prev;
        }
        let mut end = offset;
        while end < text.len() {
            let Some(ch) = text[end..].chars().next() else { break };
            if !is_word_char(ch) {
                break;
            }
            end += ch.len_utf8();
        }
        if start == end {
            start = prev_boundary(text, offset);
            end = next_boundary(text, offset);
        }
        return (start, end);
    }
    (offset, offset)
}

fn display_text(text: &str, start: usize, end: usize, secret: bool) -> String {
    if secret {
        "\u{2022}".repeat(text[start..end].chars().count())
    } else {
        text[start..end].to_string()
    }
}

fn build_ranges(
    text: &str,
    max_width: f32,
    single_line: bool,
    secret: bool,
    measure: &dyn Fn(&str) -> f32,
) -> Vec<(usize, usize)> {
    if single_line {
        return vec![(0, text.len())];
    }
    let mut ranges = Vec::new();
    let mut hard_start = 0usize;
    for part in text.split('\n') {
        let hard_end = hard_start + part.len();
        if part.is_empty() {
            ranges.push((hard_start, hard_start));
        } else {
            let mut line_start = hard_start;
            while line_start < hard_end {
                let mut last_fit = line_start;
                let mut last_space = None;
                for (idx, ch) in text[line_start..hard_end].char_indices() {
                    let cand_end = line_start + idx + ch.len_utf8();
                    let probe = display_text(text, line_start, cand_end, secret);
                    let width = measure(&probe);
                    if width <= max_width || last_fit == line_start {
                        last_fit = cand_end;
                        if ch.is_whitespace() {
                            last_space = Some(cand_end);
                        }
                    } else {
                        break;
                    }
                }
                let mut break_at = last_fit;
                if break_at < hard_end {
                    if let Some(space) = last_space {
                        if space > line_start && space < break_at {
                            break_at = space;
                        }
                    }
                }
                if break_at <= line_start {
                    break_at = next_boundary(text, line_start).max(line_start + 1).min(hard_end);
                }
                ranges.push((line_start, break_at));
                line_start = break_at;
            }
        }
        hard_start = hard_end + 1;
    }
    if ranges.is_empty() {
        ranges.push((0, 0));
    }
    ranges
}

fn shape_runs(text: &str, font: &Font, color: Hsla) -> Vec<TextRun> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![TextRun {
            len: text.len(),
            font: font.clone(),
            color,
            ..Default::default()
        }]
    }
}

impl Lattice {
    pub(crate) fn edit_state_mut(&mut self, key: &str) -> &mut EditState {
        self.edits.entry(key.to_string()).or_default()
    }

    pub(crate) fn text_input(
        &self,
        field: TextField,
        callbacks: TextCallbacks,
        cx: &mut Context<Self>,
    ) -> Div {
        let key = field.key.clone();
        let initial_edit = self.edits.get(&key).cloned().unwrap_or_default();
        let cursor = clamp_boundary(&field.value, initial_edit.cursor);
        let anchor = clamp_boundary(&field.value, initial_edit.anchor);
        let single_line = field.single_line;
        let rows = field.rows.max(1);
        let line_height = field.size * 1.45;
        let metrics = Rc::new(RefCell::new(TextMetrics {
            line_height,
            rows,
            single_line,
            ..Default::default()
        }));
        let metrics_down = metrics.clone();
        let metrics_move = metrics.clone();
        let metrics_key = metrics.clone();
        let metrics_paint = metrics.clone();
        let key_mouse = key.clone();
        let key_move = key.clone();
        let key_up = key.clone();
        let handle = field.handle.clone();
        let handle_click = handle.clone();
        let focused = field.focused;
        let text_rc = Rc::new(RefCell::new(field.value.clone()));
        let text_for_key = text_rc.clone();
        let text_for_mouse = text_rc.clone();
        let text_for_move = text_rc.clone();
        let layout_cursor = cursor;
        let layout_anchor = anchor;
        let family = field.family.clone();
        let weight = field.weight;
        let italic = field.italic;
        let font_px = field.size;
        let color = field.color;
        let placeholder = field.placeholder.clone();
        let placeholder_color = field.placeholder_color;
        let accent = field.accent;
        let selection_color = field.selection_color;
        let secret = field.secret;
        let filter = field.filter;
        let max_chars = field.max_chars;
        let key_for_layout = key.clone();
        let metrics_for_layout = metrics_paint.clone();

        let callbacks = Rc::new(callbacks);
        let callbacks_key = callbacks.clone();
        let callbacks_blur = callbacks.clone();

        div()
            .flex()
            .items_center()
            .w_full()
            .min_w(px(0.))
            .cursor_text()
            .track_focus(&handle)
            .on_mouse_down(MouseButton::Left, cx.listener({
                let key = key_mouse.clone();
                let metrics = metrics_down.clone();
                let handle = handle_click.clone();
                let text_rc = text_for_mouse.clone();
                move |this, ev: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    handle.focus(window, cx);
                    let m = metrics.borrow().clone();
                    if let Some(bounds) = m.bounds {
                        let local_x = ev.position.x.as_f32() - bounds.origin.x.as_f32();
                        let local_y = ev.position.y.as_f32() - bounds.origin.y.as_f32();
                        let text = text_rc.borrow().clone();
                        let (start, end) = hit_test(&text, &m, local_x, local_y, ev.click_count);
                        let state = this.edit_state_mut(&key);
                        state.normalize(&text);
                        if ev.click_count >= 2 {
                            state.select(start, end);
                        } else if ev.modifiers.shift {
                            state.cursor = end;
                        } else {
                            state.set_cursor(end, false);
                        }
                    }
                    this.drag_edit = Some(key.clone());
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                if !ev.dragging() || this.drag_edit.as_deref() != Some(key_move.as_str()) {
                    return;
                }
                let m = metrics_move.borrow().clone();
                if let Some(bounds) = m.bounds {
                    let local_x = ev.position.x.as_f32() - bounds.origin.x.as_f32();
                    let local_y = ev.position.y.as_f32() - bounds.origin.y.as_f32();
                    let text = text_for_move.borrow().clone();
                    let (_, end) = hit_test(&text, &m, local_x, local_y, 1);
                    let state = this.edit_state_mut(&key_move);
                    state.normalize(&text);
                    state.cursor = end;
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener({
                let key = key_up.clone();
                move |this, _, _, _| {
                    if this.drag_edit.as_deref() == Some(key.as_str()) {
                        this.drag_edit = None;
                    }
                }
            }))
            .on_mouse_up_out(MouseButton::Left, cx.listener(move |this, _, _, _| {
                if this.drag_edit.as_deref() == Some(key_up.as_str()) {
                    this.drag_edit = None;
                }
            }))
            .on_mouse_down_out(cx.listener(move |this, _, window, cx| {
                if let Some(handler) = &callbacks_blur.blur {
                    handler(this, window, cx);
                }
            }))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                let mut text = text_for_key.borrow().clone();
                let before = text.clone();
                let mut state = this.edits.remove(&key_for_layout).unwrap_or_default();
                state.normalize(&text);
                let before_cursor = state.cursor;
                let before_anchor = state.anchor;
                let metrics_now = metrics_key.borrow().clone();
                let outcome = handle_key(
                    &mut text,
                    &mut state,
                    ev,
                    cx,
                    single_line,
                    filter,
                    max_chars,
                    &metrics_now,
                );
                state.normalize(&text);
                this.edits.insert(key_for_layout.clone(), state.clone());
                *text_for_key.borrow_mut() = text.clone();
                if text != before {
                    (callbacks_key.change)(this, text);
                } else if state.cursor != before_cursor || state.anchor != before_anchor {
                    // selection/caret only
                }
                // Keyboard navigation inside a multiline field should not be
                // mistaken for text edits; the Empty branch above simply keeps
                // the caret state.
                match outcome {
                    KeyOutcome::Handled => {}
                    KeyOutcome::Enter => {
                        if let Some(handler) = &callbacks_key.enter {
                            handler(this, window, cx);
                        }
                    }
                    KeyOutcome::Escape => {
                        if let Some(handler) = &callbacks_key.escape {
                            handler(this, window, cx);
                        }
                    }
                    KeyOutcome::Tab { backward } => {
                        if let Some(handler) = &callbacks_key.tab {
                            handler(this, backward, window, cx);
                        } else {
                            if backward {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                        }
                    }
                }
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child({
                        let field_family = family.clone();
                        let field_placeholder = placeholder.clone();
                        let text_rc_paint = text_rc.clone();
                        let _ = &text_rc_paint;
                        canvas(
                            move |bounds, window, _cx| {
                                let current_text = text_rc_paint.borrow().clone();
                                let font = {
                                    let mut f = font(field_family.clone());
                                    f.weight = weight;
                                    if italic {
                                        f.style = FontStyle::Italic;
                                    }
                                    f
                                };
                                let runs = shape_runs(&current_text, &font, color);
                                let max_width = bounds.size.width.as_f32().max(8.0);
                                let shape = |s: &str| {
                                    if s.is_empty() {
                                        None
                                    } else {
                                        Some(window.text_system().shape_line(
                                            SharedString::from(s.to_string()),
                                            px(font_px),
                                            &shape_runs(s, &font, color),
                                            None,
                                        ))
                                    }
                                };
                                let measure = |s: &str| {
                                    if s.is_empty() {
                                        0.0
                                    } else {
                                        window
                                            .text_system()
                                            .shape_line(
                                                SharedString::from(s.to_string()),
                                                px(font_px),
                                                &shape_runs(s, &font, color),
                                                None,
                                            )
                                            .width()
                                            .as_f32()
                                    }
                                };
                                let _ = &runs;
                                let ranges = build_ranges(&current_text, max_width, single_line, secret, &measure);
                                let mut shaped_lines: Vec<ShapedVisual> = Vec::new();
                                let mut visual_lines: Vec<VisualLine> = Vec::new();
                                let bullet_len = "\u{2022}".len();
                                for (start, end) in &ranges {
                                    let display = display_text(&current_text, *start, *end, secret);
                                    let shaped_line = shape(&display);
                                    let mut boundaries = Vec::new();
                                    for (local, _) in current_text[*start..*end].char_indices() {
                                        let local_x = if secret {
                                            let char_index = current_text[*start..*start + local].chars().count();
                                            shaped_line
                                                .as_ref()
                                                .map(|line| line.x_for_index(char_index * bullet_len).as_f32())
                                                .unwrap_or(0.0)
                                        } else {
                                            shaped_line
                                                .as_ref()
                                                .map(|line| line.x_for_index(local).as_f32())
                                                .unwrap_or(0.0)
                                        };
                                        boundaries.push((*start + local, local_x));
                                    }
                                    let width = shaped_line
                                        .as_ref()
                                        .map(|line| line.width().as_f32())
                                        .unwrap_or(0.0);
                                    boundaries.push((*end, width));
                                    visual_lines.push(VisualLine {
                                        start: *start,
                                        end: *end,
                                        boundaries: boundaries.clone(),
                                    });
                                    shaped_lines.push(ShapedVisual {
                                        start: *start,
                                        end: *end,
                                        shaped: shaped_line,
                                        boundaries,
                                        width,
                                    });
                                }

                                let cursor = clamp_boundary(&current_text, layout_cursor);
                                let anchor = clamp_boundary(&current_text, layout_anchor);

                                let mut tm = TextMetrics {
                                    bounds: Some(bounds),
                                    lines: visual_lines,
                                    line_height,
                                    first_line: 0,
                                    rows,
                                    scroll_x: 0.0,
                                    single_line,
                                };
                                let line_count = tm.lines.len().max(1);
                                let cursor_line = tm.line_for(cursor);
                                let rows_eff = if single_line { 1 } else { rows.max(1) };
                                let max_first = line_count.saturating_sub(rows_eff);
                                let mut first = cursor_line.saturating_sub(rows_eff.saturating_sub(1));
                                first = first.min(max_first);
                                if rows_eff > 1 {
                                    // Keep a little context above the caret when possible.
                                    if cursor_line > 2 && first > 0 && cursor_line == first + rows_eff - 1 {
                                        first = first.saturating_sub(1).min(max_first);
                                    }
                                }
                                tm.first_line = first;
                                if single_line {
                                    let cx_pos = tm.x_in_line(cursor_line, cursor);
                                    tm.scroll_x = if cx_pos + 4.0 > max_width {
                                        cx_pos - max_width + 8.0
                                    } else {
                                        0.0
                                    };
                                }
                                let scroll_x = tm.scroll_x;
                                *metrics_for_layout.borrow_mut() = tm;
                                let placeholder_shaped = if current_text.is_empty() && !field_placeholder.is_empty() {
                                    Some(window.text_system().shape_line(
                                        SharedString::from(field_placeholder.clone()),
                                        px(font_px),
                                        &shape_runs(&field_placeholder, &font, placeholder_color),
                                        None,
                                    ))
                                } else {
                                    None
                                };
                                PaintData {
                                    lines: shaped_lines,
                                    placeholder: placeholder_shaped,
                                    placeholder_text: field_placeholder.clone(),
                                    placeholder_len: field_placeholder.len(),
                                    family: field_family.clone(),
                                    size: font_px,
                                    weight,
                                    italic,
                                    line_height,
                                    color,
                                    placeholder_color,
                                    accent,
                                    selection_color,
                                    focused,
                                    first_line: first,
                                    rows: rows_eff,
                                    cursor,
                                    selection: if anchor != cursor {
                                        Some((anchor.min(cursor), anchor.max(cursor)))
                                    } else {
                                        None
                                    },
                                    scroll_x,
                                    single_line,
                                    metrics: metrics_for_layout.clone(),
                                    bounds,
                                }
                            },
                            move |_bounds, data: PaintData, window, cx| {
                                let _ = (&data.metrics, &data.placeholder_text, &data.placeholder_len);
                                for (line_idx, line) in data.lines.iter().enumerate() {
                                    if line_idx < data.first_line || line_idx >= data.first_line + data.rows {
                                        continue;
                                    }
                                    let row = (line_idx - data.first_line) as f32;
                                    let y = data.bounds.origin.y.as_f32() + row * data.line_height;
                                    let x = if data.single_line {
                                        data.bounds.origin.x.as_f32() - data.scroll_x
                                    } else {
                                        data.bounds.origin.x.as_f32()
                                    };
                                    if let Some((sel_start, sel_end)) = data.selection {
                                        let from = sel_start.max(line.start);
                                        let to = sel_end.min(line.end);
                                        if from < to || (from == line.start && to == line.end && sel_start <= line.start && sel_end >= line.end && line.start != line.end) {
                                            let x0 = x + boundary_x(&line.boundaries, from, line.start);
                                            let mut x1 = x + boundary_x(&line.boundaries, to, line.start);
                                            if to >= line.end && sel_end > line.end {
                                                x1 = x + line.width + 6.0;
                                            }
                                            let width = (x1 - x0).max(1.0);
                                            window.paint_quad(fill(
                                                Bounds {
                                                    origin: point(px(x0), px(y)),
                                                    size: size(px(width), px(data.line_height)),
                                                },
                                                data.selection_color,
                                            ));
                                        }
                                    }
                                    if let Some(shaped) = &line.shaped {
                                        let _ = shaped.paint(
                                            point(px(x), px(y)),
                                            px(data.line_height),
                                            TextAlign::Left,
                                            None,
                                            window,
                                            cx,
                                        );
                                    }
                                }
                                if data.placeholder.is_some() {
                                    if let Some(ph) = &data.placeholder {
                                        let _ = ph.paint(
                                            point(data.bounds.origin.x, data.bounds.origin.y),
                                            px(data.line_height),
                                            TextAlign::Left,
                                            None,
                                            window,
                                            cx,
                                        );
                                    }
                                }
                                // Caret
                                let (cursor, anchor) = if let Some((s, e)) = data.selection {
                                    let _ = (s, e);
                                    (data.cursor, data.cursor)
                                } else {
                                    (data.cursor, data.cursor)
                                };
                                let _ = anchor;
                                let _ = (&data.family, data.size, data.weight, data.italic, data.color, data.placeholder_color);
                                let tm = data.metrics.borrow().clone();
                                let line_idx = tm.line_for(cursor);
                                if line_idx >= data.first_line && line_idx < data.first_line + data.rows {
                                    let row = (line_idx - data.first_line) as f32;
                                    let y = data.bounds.origin.y.as_f32() + row * data.line_height;
                                    let x = if data.single_line {
                                        data.bounds.origin.x.as_f32() - data.scroll_x
                                            + tm.x_in_line(line_idx, cursor)
                                    } else {
                                        data.bounds.origin.x.as_f32() + tm.x_in_line(line_idx, cursor)
                                    };
                                    if data.focused {
                                        let height = data.line_height * 0.78;
                                        let top = y + (data.line_height - height) * 0.45;
                                        window.paint_quad(fill(
                                            Bounds {
                                                origin: point(px(x), px(top)),
                                                size: size(px(1.4), px(height)),
                                            },
                                            data.accent,
                                        ));
                                    }
                                }
                            },
                        )
                        .w_full()
                        .h(px(line_height * rows as f32))
                    }),
            )
    }

}

fn boundary_x(boundaries: &[(usize, f32)], byte: usize, _line_start: usize) -> f32 {
    let mut best = 0.0;
    let mut best_dist = usize::MAX;
    for (at, x) in boundaries {
        let dist = at.abs_diff(byte);
        if dist < best_dist {
            best_dist = dist;
            best = *x;
        }
    }
    best
}
