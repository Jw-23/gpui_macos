//! Native macOS [`DatePicker`] (`Compact` popover & `Graphical` calendar grid) and [`TimePicker`].

use std::rc::Rc;

use gpui::{
    Anchor, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, StatefulInteractiveElement, Styled, Window, anchored, deferred,
    div, px,
};
use gpui_macos_core::{MacDate, MacTime, day_of_week, days_in_month};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type DateChangeHandler = Rc<dyn Fn(&MacDate, &mut Window, &mut App) + 'static>;
type TimeChangeHandler = Rc<dyn Fn(&MacTime, &mut Window, &mut App) + 'static>;
type VoidHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Display mode for [`DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DatePickerMode {
    /// Inline compact button displaying the selected date; clicking opens a calendar popover.
    #[default]
    Compact,
    /// Inline month calendar grid (`NSDatePickerStyle::ClockAndCalendar` style).
    Graphical,
}

/// Native macOS calendar date picker.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    date: MacDate,
    mode: DatePickerMode,
    open: bool,
    on_toggle: Option<VoidHandler>,
    on_change: Option<DateChangeHandler>,
}

impl DatePicker {
    /// Creates a new date picker initialized to `date`.
    pub fn new(id: impl Into<ElementId>, date: MacDate) -> Self {
        Self {
            id: id.into(),
            date,
            mode: DatePickerMode::Compact,
            open: false,
            on_toggle: None,
            on_change: None,
        }
    }

    /// Chooses between [`DatePickerMode::Compact`] and [`DatePickerMode::Graphical`].
    pub fn mode(mut self, mode: DatePickerMode) -> Self {
        self.mode = mode;
        self
    }

    /// Controls popover visibility when in [`DatePickerMode::Compact`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the compact trigger is clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Called whenever a day or month navigation arrow is selected.
    pub fn on_change(mut self, handler: impl Fn(&MacDate, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn render_calendar_grid(&self, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let base_id = self.id.clone();
        let date = self.date;
        let prev_date = date.prev_month();
        let next_date = date.next_month();

        let mut prev_btn = div()
            .id(ElementId::Name(format!("{:?}-prev", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .size(px(22.0))
            .rounded(px(5.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(
                Icon::new(SfSymbol::ChevronLeft)
                    .point_size(px(10.0))
                    .weight(SymbolWeight::Semibold)
                    .color(colors.label),
            );

        if let Some(h) = self.on_change.clone() {
            prev_btn = prev_btn.on_click(move |_: &ClickEvent, window, cx| h(&prev_date, window, cx));
        }

        let mut next_btn = div()
            .id(ElementId::Name(format!("{:?}-next", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .size(px(22.0))
            .rounded(px(5.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(
                Icon::new(SfSymbol::ChevronRight)
                    .point_size(px(10.0))
                    .weight(SymbolWeight::Semibold)
                    .color(colors.label),
            );

        if let Some(h) = self.on_change.clone() {
            next_btn = next_btn.on_click(move |_: &ClickEvent, window, cx| h(&next_date, window, cx));
        }

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pb(px(8.0))
            .child(
                div()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(format!("{} {}", date.month_name(), date.year)),
            )
            .child(div().flex().flex_row().gap(px(2.0)).child(prev_btn).child(next_btn));

        let mut weekdays = div().flex().flex_row().w_full().pb(px(4.0));
        for wd in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
            weekdays = weekdays.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.0))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.secondary_label)
                    .child(wd),
            );
        }

        let first_dow = day_of_week(date.year, date.month, 1) as usize;
        let total_days = days_in_month(date.year, date.month) as usize;

        let mut grid = div().flex().flex_col().gap(px(2.0));
        let mut cell_idx = 0usize;
        while cell_idx < first_dow + total_days {
            let mut week_row = div().flex().flex_row();
            for _ in 0..7 {
                if cell_idx < first_dow || cell_idx >= first_dow + total_days {
                    week_row = week_row.child(div().size(px(30.0)));
                } else {
                    let day_num = (cell_idx - first_dow + 1) as u8;
                    let is_selected = day_num == date.day;
                    let target = MacDate::new(date.year, date.month, day_num);
                    let day_id = ElementId::Name(
                        format!("{:?}-d-{}-{}-{}", base_id, date.year, date.month, day_num).into(),
                    );

                    let mut cell = div()
                        .id(day_id)
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(30.0))
                        .rounded_full()
                        .text_size(px(12.0))
                        .cursor_pointer()
                        .text_color(if is_selected {
                            colors.accent_text
                        } else {
                            colors.label
                        })
                        .font_weight(if is_selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .child(day_num.to_string());

                    if is_selected {
                        cell = cell.bg(colors.accent);
                    } else {
                        cell = cell.hover(move |s| s.bg(colors.control_hover));
                    }

                    if let Some(h) = self.on_change.clone() {
                        cell = cell.on_click(move |_: &ClickEvent, window, cx| {
                            h(&target, window, cx);
                        });
                    }

                    week_row = week_row.child(cell);
                }
                cell_idx += 1;
            }
            grid = grid.child(week_row);
        }

        div()
            .flex()
            .flex_col()
            .w(px(234.0))
            .p(px(12.0))
            .rounded(theme.radii.popover)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.card.clone())
            .child(header)
            .child(weekdays)
            .child(grid)
    }
}

impl RenderOnce for DatePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.mode {
            DatePickerMode::Graphical => self.render_calendar_grid(cx).into_any_element(),
            DatePickerMode::Compact => {
                let theme = cx.theme();
                let colors = theme.colors;

                let mut trigger = div()
                    .id(self.id.clone())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(26.0))
                    .px(px(10.0))
                    .rounded(px(7.0))
                    .bg(colors.control_bg)
                    .border_1()
                    .border_color(colors.control_border)
                    .shadow(theme.shadows.control.clone())
                    .cursor_pointer()
                    .hover(move |s| s.bg(colors.control_hover))
                    .child(
                        Icon::new(SfSymbol::Calendar)
                            .point_size(px(12.5))
                            .color(colors.accent),
                    )
                    .child(
                        div()
                            .text_size(theme.typography.body)
                            .text_color(colors.label)
                            .child(self.date.format_medium()),
                    );

                if let Some(toggle) = self.on_toggle.clone() {
                    trigger = trigger.on_click(move |_: &ClickEvent, window, cx| {
                        toggle(window, cx);
                    });
                }

                let mut root = div().relative().child(trigger);
                if self.open {
                    let cal = self.render_calendar_grid(cx);
                    root = root.child(
                        deferred(anchored().anchor(Anchor::TopLeft).child(div().mt(px(4.0)).child(cal)))
                            .with_priority(25),
                    );
                }
                root.into_any_element()
            }
        }
    }
}

/// Compact macOS wall-clock time picker.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    time: MacTime,
    on_change: Option<TimeChangeHandler>,
}

impl TimePicker {
    /// Creates a new time picker.
    pub fn new(id: impl Into<ElementId>, time: MacTime) -> Self {
        Self {
            id: id.into(),
            time,
            on_change: None,
        }
    }

    /// Called with the updated [`MacTime`] when hour/minute steppers are clicked.
    pub fn on_change(mut self, handler: impl Fn(&MacTime, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TimePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let next_hour = MacTime::new((self.time.hour + 1) % 24, self.time.minute);
        let next_min = MacTime::new(self.time.hour, (self.time.minute + 15) % 60);

        let mut h_btn = div()
            .id(ElementId::Name(format!("{:?}-h", self.id).into()))
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(format!("{:02}", self.time.hour));

        let mut m_btn = div()
            .id(ElementId::Name(format!("{:?}-m", self.id).into()))
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(format!("{:02}", self.time.minute));

        if let Some(h) = self.on_change.clone() {
            h_btn = h_btn.on_click(move |_: &ClickEvent, window, cx| h(&next_hour, window, cx));
        }
        if let Some(h) = self.on_change {
            m_btn = m_btn.on_click(move |_: &ClickEvent, window, cx| h(&next_min, window, cx));
        }

        div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .h(px(26.0))
            .px(px(8.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .text_size(theme.typography.body)
            .text_color(colors.label)
            .child(
                Icon::new(SfSymbol::Clock)
                    .point_size(px(12.0))
                    .color(colors.secondary_label),
            )
            .child(h_btn)
            .child(div().text_color(colors.tertiary_label).child(":"))
            .child(m_btn)
    }
}
