//! System Settings-style grouped inset [`FormSection`] and [`FormRow`].

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use gpui_macos_theme::ActiveTheme;

/// A single row inside a [`FormSection`], with title, optional description, and trailing control.
#[derive(IntoElement)]
pub struct FormRow {
    title: SharedString,
    description: Option<SharedString>,
    control: Option<AnyElement>,
}

impl FormRow {
    /// Creates a new form row.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            control: None,
        }
    }

    /// Adds secondary helper text below the row title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attaches the trailing interactive control.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for FormRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut left = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(desc) = self.description {
            left = left.child(
                div()
                    .text_size(theme.typography.subheadline)
                    .text_color(colors.secondary_label)
                    .child(desc),
            );
        }

        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .px(px(14.0))
            .py(px(10.0))
            .child(left);

        if let Some(control) = self.control {
            row = row.child(div().flex_shrink_0().child(control));
        }

        row
    }
}

/// Grouped inset form container modeled after macOS System Settings.
#[derive(IntoElement)]
pub struct FormSection {
    title: Option<SharedString>,
    footer: Option<SharedString>,
    rows: Vec<FormRow>,
}

impl FormSection {
    /// Creates a new titled form section.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            footer: None,
            rows: Vec::new(),
        }
    }

    /// Creates an untitled form section.
    pub fn untitled() -> Self {
        Self {
            title: None,
            footer: None,
            rows: Vec::new(),
        }
    }

    /// Adds a row separated automatically by hairline dividers.
    pub fn row(mut self, row: FormRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds subtle explanatory footer text beneath the card.
    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }
}

impl RenderOnce for FormSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut card = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline)
            .overflow_hidden();

        for (idx, row) in self.rows.into_iter().enumerate() {
            if idx > 0 {
                card = card.child(div().mx(px(14.0)).h(px(1.0)).bg(colors.separator));
            }
            card = card.child(row);
        }

        let mut outer = div().flex().flex_col().gap(px(6.0)).w_full();

        if let Some(title) = self.title {
            outer = outer.child(
                div()
                    .px(px(6.0))
                    .text_size(theme.typography.headline)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(title),
            );
        }

        outer = outer.child(card);

        if let Some(footer) = self.footer {
            outer = outer.child(
                div()
                    .px(px(6.0))
                    .text_size(theme.typography.footnote)
                    .text_color(colors.secondary_label)
                    .child(footer),
            );
        }

        outer
    }
}
