//! Small semantic [`Badge`] pills and hairline [`Divider`] separators.

use gpui::{App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, hsla, px};
use gpui_macos_theme::ActiveTheme;

/// Visual tone for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    /// Neutral subtle pill.
    #[default]
    Neutral,
    /// Accent-tinted pill.
    Accent,
    /// Semantic success pill.
    Success,
    /// Semantic warning pill.
    Warning,
    /// Semantic destructive/error pill.
    Destructive,
}

/// Compact pill badge commonly used for counts, status, and sidebar indicators.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    /// Creates a neutral badge.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Neutral,
        }
    }

    /// Sets the badge tone.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Convenience constructor for an accent badge.
    pub fn accent(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(BadgeVariant::Accent)
    }

    /// Convenience constructor for a success badge.
    pub fn success(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(BadgeVariant::Success)
    }

    /// Convenience constructor for a warning badge.
    pub fn warning(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(BadgeVariant::Warning)
    }

    /// Convenience constructor for a destructive badge.
    pub fn destructive(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(BadgeVariant::Destructive)
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (bg, fg) = match self.variant {
            BadgeVariant::Neutral => (colors.track_bg, colors.secondary_label),
            BadgeVariant::Accent => (colors.accent_soft, colors.accent),
            BadgeVariant::Success => (
                hsla(colors.success.h, colors.success.s, colors.success.l, 0.16),
                colors.success,
            ),
            BadgeVariant::Warning => (
                hsla(colors.warning.h, colors.warning.s, colors.warning.l, 0.16),
                colors.warning,
            ),
            BadgeVariant::Destructive => (
                hsla(
                    colors.destructive.h,
                    colors.destructive.s,
                    colors.destructive.l,
                    0.16,
                ),
                colors.destructive,
            ),
        };

        div()
            .flex()
            .items_center()
            .justify_center()
            .px(px(7.0))
            .py(px(2.0))
            .rounded_full()
            .bg(bg)
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg)
            .child(self.label)
    }
}

/// Hairline horizontal or vertical macOS separator.
#[derive(IntoElement)]
pub struct Divider {
    vertical: bool,
}

impl Divider {
    /// Creates a horizontal 1px hairline divider.
    pub fn horizontal() -> Self {
        Self { vertical: false }
    }

    /// Creates a vertical 1px hairline divider.
    pub fn vertical() -> Self {
        Self { vertical: true }
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().colors.separator;
        if self.vertical {
            div().w(px(1.0)).h_full().bg(color).flex_shrink_0()
        } else {
            div().h(px(1.0)).w_full().bg(color).flex_shrink_0()
        }
    }
}
