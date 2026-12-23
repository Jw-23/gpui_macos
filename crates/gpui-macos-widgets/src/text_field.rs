//! Real interactive macOS text inputs: [`TextInputState`], [`TextField`], [`PasswordField`],
//! [`SearchField`], and [`TextArea`].

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClickEvent, Context, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, TextRun, Window, canvas,
    div, font, px,
};
use gpui_macos_core::{Disableable, Sizable};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::{ActiveTheme, ControlSize};

const TEXT_AREA_LINE_HEIGHT: f32 = 19.0;

/// Mutable state backing [`TextField`], [`PasswordField`], [`SearchField`], [`TextArea`],
/// and [`ComboBox`](crate::ComboBox).
pub struct TextInputState {
    focus_handle: FocusHandle,
    text: String,
    /// Byte offset cursor position (always kept on a valid UTF-8 char boundary).
    cursor: usize,
    multiline: bool,
    /// Last painted content bounds used for pointer-to-cursor hit-testing in [`TextArea`].
    content_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl TextInputState {
    /// Creates a new single-line input state initialized with `initial`.
    pub fn new(initial: impl Into<String>, cx: &mut Context<Self>) -> Self {
        let text = initial.into();
        let cursor = text.len();
        Self {
            focus_handle: cx.focus_handle(),
            text,
            cursor,
            multiline: false,
            content_bounds: Rc::new(Cell::new(None)),
        }
    }

    /// Creates a new multi-line input state (allows `Enter` to insert newlines).
    pub fn multiline(initial: impl Into<String>, cx: &mut Context<Self>) -> Self {
        let mut s = Self::new(initial, cx);
        s.multiline = true;
        s
    }

    /// Returns the current text content.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text content and moves the cursor to the end.
    pub fn set_text(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.text = value.into();
        self.cursor = self.text.len();
        cx.notify();
    }

    /// Clears all text.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.text.clear();
        self.cursor = 0;
        cx.notify();
    }

    /// Inserts a string slice at the cursor position.
    pub fn insert_str(&mut self, s: &str) {
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    /// Deletes the character immediately before the cursor.
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let prev = prev_char_boundary(&self.text, self.cursor);
        self.text.drain(prev..self.cursor);
        self.cursor = prev;
    }

    /// Deletes the character immediately after the cursor.
    pub fn delete_forward(&mut self) {
        if self.cursor >= self.text.len() {
            return;
        }
        let next = next_char_boundary(&self.text, self.cursor);
        self.text.drain(self.cursor..next);
    }

    /// Moves the cursor one character left.
    pub fn move_left(&mut self) {
        self.cursor = prev_char_boundary(&self.text, self.cursor);
    }

    /// Returns the current cursor byte offset.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Moves the cursor to `offset`, clamping to a valid UTF-8 character boundary.
    pub fn set_cursor(&mut self, offset: usize, cx: &mut Context<Self>) {
        let mut idx = offset.min(self.text.len());
        while idx > 0 && !self.text.is_char_boundary(idx) {
            idx -= 1;
        }
        if self.cursor != idx {
            self.cursor = idx;
            cx.notify();
        }
    }

    /// Moves the cursor one character right.
    pub fn move_right(&mut self) {
        self.cursor = next_char_boundary(&self.text, self.cursor);
    }

    /// Moves the cursor one line up in multi-line text, preserving column when possible.
    pub fn move_up(&mut self) {
        let lines = line_ranges(&self.text);
        let cur_idx = line_index_for_cursor(&lines, self.cursor);
        if cur_idx == 0 {
            self.cursor = 0;
            return;
        }
        let col = self.text[lines[cur_idx].0..self.cursor].chars().count();
        let (prev_start, prev_end) = lines[cur_idx - 1];
        self.cursor = byte_offset_for_col(&self.text[prev_start..prev_end], col) + prev_start;
    }

    /// Moves the cursor one line down in multi-line text, preserving column when possible.
    pub fn move_down(&mut self) {
        let lines = line_ranges(&self.text);
        let cur_idx = line_index_for_cursor(&lines, self.cursor);
        if cur_idx + 1 >= lines.len() {
            self.cursor = self.text.len();
            return;
        }
        let col = self.text[lines[cur_idx].0..self.cursor].chars().count();
        let (next_start, next_end) = lines[cur_idx + 1];
        self.cursor = byte_offset_for_col(&self.text[next_start..next_end], col) + next_start;
    }

    /// Handles a GPUI [`KeyDownEvent`].
    pub fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        if ks.modifiers.platform || ks.modifiers.control {
            return;
        }

        match ks.key.as_str() {
            "backspace" => self.backspace(),
            "delete" => self.delete_forward(),
            "left" => self.move_left(),
            "right" => self.move_right(),
            "up" if self.multiline => self.move_up(),
            "down" if self.multiline => self.move_down(),
            "home" => self.cursor = 0,
            "end" => self.cursor = self.text.len(),
            "enter" => {
                if self.multiline {
                    self.insert_str("\n");
                }
            }
            "space" => self.insert_str(" "),
            _ => {
                if let Some(ch) = ks.key_char.as_deref() {
                    if !ch.is_empty() && !ch.chars().any(char::is_control) {
                        self.insert_str(ch);
                    }
                } else if ks.key.chars().count() == 1 {
                    self.insert_str(&ks.key);
                }
            }
        }
        cx.notify();
    }

    /// Splits text into `(before_cursor, after_cursor)` for caret rendering.
    pub fn split_at_cursor(&self) -> (&str, &str) {
        let idx = self.cursor.min(self.text.len());
        self.text.split_at(idx)
    }

    /// Returns a cloned [`FocusHandle`].
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Focusable for TextInputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn prev_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    if i == 0 {
        return 0;
    }
    i -= 1;
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn next_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    if i >= s.len() {
        return s.len();
    }
    i += 1;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

/// Returns `(byte_start, byte_end)` ranges for each `'\n'`-separated line (excluding `'\n'`).
fn line_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for (idx, b) in text.bytes().enumerate() {
        if b == b'\n' {
            ranges.push((start, idx));
            start = idx + 1;
        }
    }
    ranges.push((start, text.len()));
    ranges
}

fn line_index_for_cursor(lines: &[(usize, usize)], cursor: usize) -> usize {
    for (idx, &(start, end)) in lines.iter().enumerate() {
        if cursor >= start && cursor <= end {
            return idx;
        }
    }
    lines.len().saturating_sub(1)
}

fn byte_offset_for_col(line: &str, target_col: usize) -> usize {
    line.char_indices()
        .nth(target_col)
        .map(|(idx, _)| idx)
        .unwrap_or(line.len())
}

fn render_text_with_caret(
    text: &str,
    cursor: usize,
    placeholder: SharedString,
    is_focused: bool,
    masked: bool,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors;
    let is_empty = text.is_empty();

    if is_empty {
        let mut row = div().flex().flex_row().items_center().min_w_0().flex_1();
        if is_focused {
            row = row.child(div().w(px(1.5)).h(px(14.0)).bg(colors.accent).flex_shrink_0());
        }
        return row.child(div().text_color(colors.tertiary_label).child(placeholder));
    }

    let (before_raw, after_raw) = text.split_at(cursor.min(text.len()));
    let before: SharedString = if masked {
        "•".repeat(before_raw.chars().count()).into()
    } else {
        before_raw.to_owned().into()
    };
    let after: SharedString = if masked {
        "•".repeat(after_raw.chars().count()).into()
    } else {
        after_raw.to_owned().into()
    };

    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .flex_1()
        .min_w_0()
        .text_color(colors.label)
        .overflow_hidden()
        .child(before);

    if is_focused {
        row = row.child(div().w(px(1.5)).h(px(14.0)).bg(colors.accent).flex_shrink_0());
    }

    row.child(after)
}

/// Interactive single-line macOS text input backed by `Entity<TextInputState>`.
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    state: Entity<TextInputState>,
    placeholder: SharedString,
    leading_icon: Option<SfSymbol>,
    size: ControlSize,
    invalid: bool,
    disabled: bool,
}

impl TextField {
    /// Creates an interactive text field connected to `state`.
    pub fn new(id: impl Into<ElementId>, state: Entity<TextInputState>) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: SharedString::default(),
            leading_icon: None,
            size: ControlSize::Regular,
            invalid: false,
            disabled: false,
        }
    }

    /// Sets placeholder text shown when empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Adds a leading SF Symbol icon inside the field.
    pub fn leading_icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.leading_icon = Some(symbol.into());
        self
    }

    /// Marks the field with a destructive validation outline.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Sizable for TextField {
    fn with_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl Disableable for TextField {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let metrics = theme.control_metrics(self.size);
        let state_read = self.state.read(cx);
        let focus_handle = state_read.focus_handle();
        let is_focused = focus_handle.is_focused(window);
        let text = state_read.text.clone();
        let cursor = state_read.cursor;
        let is_empty = text.is_empty();

        let border_color = if self.invalid {
            colors.destructive
        } else if is_focused {
            colors.accent
        } else {
            colors.control_border
        };

        let mut field = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .h(metrics.height)
            .px(px(9.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(border_color)
            .text_size(metrics.font_size)
            .cursor_text();

        if !self.disabled {
            let state_for_click = self.state.clone();
            let fh = focus_handle.clone();
            let state_for_key = self.state.clone();
            field = field
                .track_focus(&focus_handle)
                .on_click(move |_: &ClickEvent, window, cx| {
                    fh.focus(window, cx);
                    let _ = state_for_click;
                })
                .on_key_down(move |event: &KeyDownEvent, _window, cx| {
                    state_for_key.update(cx, |s, cx| s.handle_key_down(event, cx));
                });
        }

        if let Some(icon) = self.leading_icon {
            field = field.child(
                Icon::new(icon)
                    .point_size(metrics.icon_size - px(1.0))
                    .color(if is_focused {
                        colors.accent
                    } else {
                        colors.secondary_label
                    }),
            );
        }

        field = field.child(render_text_with_caret(
            &text,
            cursor,
            self.placeholder,
            is_focused,
            false,
            cx,
        ));

        if !is_empty && !self.disabled {
            let state_for_clear = self.state;
            field = field.child(
                div()
                    .id(ElementId::Name(format!("{:?}-clear", self.id).into()))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, _window, cx| {
                        cx.stop_propagation();
                        state_for_clear.update(cx, |s, cx| s.clear(cx));
                    })
                    .child(
                        Icon::new(SfSymbol::XmarkCircleFill)
                            .point_size(px(12.5))
                            .color(colors.tertiary_label),
                    ),
            );
        }

        if self.disabled {
            field.opacity(0.45)
        } else {
            field
        }
    }
}

type RevealToggleHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Interactive masked password field with SF Symbol reveal toggle (`eye` / `eye.slash`).
#[derive(IntoElement)]
pub struct PasswordField {
    id: ElementId,
    state: Entity<TextInputState>,
    revealed: bool,
    on_toggle_reveal: Option<RevealToggleHandler>,
}

impl PasswordField {
    /// Creates a new interactive password field.
    pub fn new(id: impl Into<ElementId>, state: Entity<TextInputState>, revealed: bool) -> Self {
        Self {
            id: id.into(),
            state,
            revealed,
            on_toggle_reveal: None,
        }
    }

    /// Called when the eye toggle button is clicked.
    pub fn on_toggle_reveal(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle_reveal = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for PasswordField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let sr = self.state.read(cx);
        let focus_handle = sr.focus_handle();
        let is_focused = focus_handle.is_focused(window);
        let text = sr.text.clone();
        let cursor = sr.cursor;

        let mut btn = div()
            .id(ElementId::Name(format!("{:?}-eye", self.id).into()))
            .cursor_pointer()
            .child(
                Icon::new(if self.revealed {
                    SfSymbol::EyeSlash
                } else {
                    SfSymbol::Eye
                })
                .point_size(px(13.0))
                .color(colors.secondary_label),
            );

        if let Some(handler) = self.on_toggle_reveal {
            btn = btn.on_click(move |_: &ClickEvent, window, cx| {
                cx.stop_propagation();
                handler(window, cx);
            });
        }

        let fh = focus_handle.clone();
        let state_for_key = self.state;

        div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .h(px(26.0))
            .px(px(9.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(if is_focused {
                colors.accent
            } else {
                colors.control_border
            })
            .text_size(px(13.0))
            .cursor_text()
            .track_focus(&focus_handle)
            .on_click(move |_: &ClickEvent, window, cx| fh.focus(window, cx))
            .on_key_down(move |event: &KeyDownEvent, _window, cx| {
                state_for_key.update(cx, |s, cx| s.handle_key_down(event, cx));
            })
            .child(
                Icon::new(SfSymbol::LockFill)
                    .point_size(px(11.5))
                    .color(if is_focused {
                        colors.accent
                    } else {
                        colors.secondary_label
                    }),
            )
            .child(render_text_with_caret(
                &text,
                cursor,
                "Password".into(),
                is_focused,
                !self.revealed,
                cx,
            ))
            .child(btn)
    }
}

/// Interactive rounded pill macOS search bar (`NSSearchField`).
#[derive(IntoElement)]
pub struct SearchField {
    id: ElementId,
    state: Entity<TextInputState>,
    placeholder: SharedString,
}

impl SearchField {
    /// Creates a new interactive search field connected to `state`.
    pub fn new(id: impl Into<ElementId>, state: Entity<TextInputState>) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: "Search".into(),
        }
    }

    /// Sets placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let sr = self.state.read(cx);
        let focus_handle = sr.focus_handle();
        let is_focused = focus_handle.is_focused(window);
        let text = sr.text.clone();
        let cursor = sr.cursor;
        let is_empty = text.is_empty();
        let fh = focus_handle.clone();
        let state_for_key = self.state.clone();

        let mut bar = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .h(px(26.0))
            .px(px(10.0))
            .rounded_full()
            .bg(colors.track_bg)
            .border_1()
            .border_color(if is_focused {
                colors.accent
            } else {
                gpui::transparent_black()
            })
            .text_size(px(12.5))
            .cursor_text()
            .track_focus(&focus_handle)
            .on_click(move |_: &ClickEvent, window, cx| fh.focus(window, cx))
            .on_key_down(move |event: &KeyDownEvent, _window, cx| {
                state_for_key.update(cx, |s, cx| s.handle_key_down(event, cx));
            })
            .child(
                Icon::new(SfSymbol::MagnifyingGlass)
                    .point_size(px(12.0))
                    .weight(SymbolWeight::Medium)
                    .color(if is_focused {
                        colors.accent
                    } else {
                        colors.secondary_label
                    }),
            )
            .child(render_text_with_caret(
                &text,
                cursor,
                self.placeholder,
                is_focused,
                false,
                cx,
            ));

        if !is_empty {
            let state_for_clear = self.state;
            bar = bar.child(
                div()
                    .id(ElementId::Name(format!("{:?}-sclear", self.id).into()))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, _window, cx| {
                        cx.stop_propagation();
                        state_for_clear.update(cx, |s, cx| s.clear(cx));
                    })
                    .child(
                        Icon::new(SfSymbol::XmarkCircleFill)
                            .point_size(px(12.0))
                            .color(colors.tertiary_label),
                    ),
            );
        }

        bar
    }
}

/// Interactive multi-line macOS text editor (`NSTextView` surface).
#[derive(IntoElement)]
pub struct TextArea {
    id: ElementId,
    state: Entity<TextInputState>,
    placeholder: SharedString,
    min_height: gpui::Pixels,
}

impl TextArea {
    /// Creates a new interactive multi-line text area.
    pub fn new(id: impl Into<ElementId>, state: Entity<TextInputState>) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: SharedString::default(),
            min_height: px(76.0),
        }
    }

    /// Sets placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets minimum height.
    pub fn min_height(mut self, height: impl Into<gpui::Pixels>) -> Self {
        self.min_height = height.into();
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let font_size = theme.typography.body;
        let font_family = theme.typography.font_family.clone();
        let sr = self.state.read(cx);
        let focus_handle = sr.focus_handle();
        let is_focused = focus_handle.is_focused(window);
        let text = sr.text.clone();
        let cursor = sr.cursor.min(text.len());
        let is_empty = text.is_empty();
        let content_bounds_cell = sr.content_bounds.clone();
        let bounds_for_canvas = content_bounds_cell.clone();
        let fh = focus_handle.clone();
        let state_for_key = self.state.clone();
        let state_for_mouse = self.state;

        let lines = line_ranges(&text);
        let active_line_idx = line_index_for_cursor(&lines, cursor);

        let mut lines_col = div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_h(px(TEXT_AREA_LINE_HEIGHT));

        if is_empty {
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .h(px(TEXT_AREA_LINE_HEIGHT))
                .w_full();
            if is_focused {
                row = row.child(
                    div()
                        .w(px(1.5))
                        .h(px(15.0))
                        .bg(colors.accent)
                        .flex_shrink_0(),
                );
            }
            lines_col = lines_col.child(row.child(div().text_color(colors.tertiary_label).child(self.placeholder)));
        } else {
            for (idx, &(start, end)) in lines.iter().enumerate() {
                let line_str = &text[start..end];
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(TEXT_AREA_LINE_HEIGHT))
                    .w_full()
                    .text_color(colors.label)
                    .whitespace_nowrap();

                if is_focused && idx == active_line_idx {
                    let local_cursor = cursor.saturating_sub(start).min(line_str.len());
                    let (before, after) = line_str.split_at(local_cursor);
                    row = row
                        .child(before.to_owned())
                        .child(
                            div()
                                .w(px(1.5))
                                .h(px(15.0))
                                .bg(colors.accent)
                                .flex_shrink_0(),
                        )
                        .child(after.to_owned());
                } else {
                    row = row.child(line_str.to_owned());
                }

                lines_col = lines_col.child(row);
            }
        }

        // Capture exact painted bounds of the inner text box for pixel-accurate click hit-testing.
        let bounds_tracker = canvas(
            move |bounds, _window, _cx| {
                bounds_for_canvas.set(Some(bounds));
            },
            |_bounds, _state, _window, _cx| {},
        )
        .absolute()
        .inset_0();

        div()
            .id(self.id)
            .w_full()
            .min_h(self.min_height)
            .p(px(10.0))
            .rounded(px(8.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(if is_focused {
                colors.accent
            } else {
                colors.control_border
            })
            .text_size(font_size)
            .cursor_text()
            .track_focus(&focus_handle)
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                fh.focus(window, cx);
                let Some(bounds) = content_bounds_cell.get() else {
                    return;
                };
                let local_x = (event.position.x - bounds.left()).max(px(0.0));
                let local_y = (event.position.y - bounds.top()).max(px(0.0));

                let current_text = state_for_mouse.read(cx).text.clone();
                if current_text.is_empty() {
                    state_for_mouse.update(cx, |s, cx| s.set_cursor(0, cx));
                    return;
                }

                let cur_lines = line_ranges(&current_text);
                let row_idx = ((f32::from(local_y) / TEXT_AREA_LINE_HEIGHT).floor() as usize)
                    .min(cur_lines.len().saturating_sub(1));
                let (line_start, line_end) = cur_lines[row_idx];
                let line_text = SharedString::from(current_text[line_start..line_end].to_owned());

                let col_byte = if line_text.is_empty() {
                    0
                } else {
                    let run = TextRun {
                        len: line_text.len(),
                        font: font(font_family.clone()),
                        color: colors.label,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window
                        .text_system()
                        .shape_line(line_text, font_size, &[run], None);
                    shaped.closest_index_for_x(local_x)
                };

                state_for_mouse.update(cx, |s, cx| s.set_cursor(line_start + col_byte, cx));
            })
            .on_key_down(move |event: &KeyDownEvent, _window, cx| {
                state_for_key.update(cx, |s, cx| s.handle_key_down(event, cx));
            })
            .child(lines_col.child(bounds_tracker))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_char_boundaries_work() {
        let s = "hi⌘a";
        assert_eq!(prev_char_boundary(s, s.len()), 5);
        assert_eq!(prev_char_boundary(s, 5), 2);
        assert_eq!(next_char_boundary(s, 2), 5);
    }

    #[test]
    fn utf8_char_boundaries_edge_cases() {
        assert_eq!(prev_char_boundary("", 0), 0);
        assert_eq!(prev_char_boundary("", 5), 0);
        assert_eq!(next_char_boundary("", 0), 0);
        assert_eq!(next_char_boundary("", 5), 0);

        let emoji = "a🎉b";
        // 'a' = 0..1, '🎉' = 1..5, 'b' = 5..6
        assert_eq!(prev_char_boundary(emoji, 0), 0);
        assert_eq!(next_char_boundary(emoji, 0), 1);
        assert_eq!(next_char_boundary(emoji, 1), 5);
        assert_eq!(prev_char_boundary(emoji, 5), 1);
        assert_eq!(next_char_boundary(emoji, 6), 6);
        assert_eq!(next_char_boundary(emoji, 99), 6);
        // Mid-codepoint offsets still land on valid char boundaries
        assert_eq!(prev_char_boundary(emoji, 3), 1);
        assert_eq!(next_char_boundary(emoji, 3), 5);

        let cjk = "你好";
        assert_eq!(prev_char_boundary(cjk, cjk.len()), 3);
        assert_eq!(prev_char_boundary(cjk, 3), 0);
        assert_eq!(next_char_boundary(cjk, 0), 3);
        assert_eq!(next_char_boundary(cjk, 3), 6);
    }

    #[test]
    fn line_ranges_and_index_lookup_work() {
        assert_eq!(line_ranges(""), vec![(0, 0)]);
        let multi = "abc\nde\n\n你好";
        let ranges = line_ranges(multi);
        assert_eq!(ranges, vec![(0, 3), (4, 6), (7, 7), (8, multi.len())]);
        assert_eq!(line_index_for_cursor(&ranges, 0), 0);
        assert_eq!(line_index_for_cursor(&ranges, 3), 0);
        assert_eq!(line_index_for_cursor(&ranges, 4), 1);
        assert_eq!(line_index_for_cursor(&ranges, 7), 2);
        assert_eq!(line_index_for_cursor(&ranges, multi.len()), 3);
    }
}
