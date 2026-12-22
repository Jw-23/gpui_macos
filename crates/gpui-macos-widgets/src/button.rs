//! Native macOS push, accent, borderless, destructive, and icon buttons.

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::{Disableable, Iconable, Sizable, Tooltipable};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::{ActiveTheme, ControlSize};

type ClickHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Visual style variant for [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Accent-filled default action button (e.g., "Save", "OK").
    Primary,
    /// Standard macOS push button with hairline border and subtle elevation.
    #[default]
    Secondary,
    /// Transparent borderless button used in toolbars and inline actions.
    Borderless,
    /// Semantic destructive action button (e.g., "Delete").
    Destructive,
}

/// Ergonomic macOS-styled button supporting native SF Symbols and `ControlSize`.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    variant: ButtonVariant,
    size: ControlSize,
    icon: Option<SfSymbol>,
    trailing_icon: Option<SfSymbol>,
    shortcut: Option<SharedString>,
    tooltip_text: Option<SharedString>,
    disabled: bool,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// Creates a standard secondary push button with a label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        let id = ElementId::Name(format!("mac-btn-{}", label).into());
        Self {
            id,
            label: Some(label),
            variant: ButtonVariant::Secondary,
            size: ControlSize::Regular,
            icon: None,
            trailing_icon: None,
            shortcut: None,
            tooltip_text: None,
            disabled: false,
            selected: false,
            on_click: None,
        }
    }

    /// Creates a primary accent-filled button.
    pub fn primary(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(ButtonVariant::Primary)
    }

    /// Creates a standard secondary push button.
    pub fn secondary(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(ButtonVariant::Secondary)
    }

    /// Creates a borderless toolbar/text button.
    pub fn borderless(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(ButtonVariant::Borderless)
    }

    /// Creates a destructive (red) button.
    pub fn destructive(label: impl Into<SharedString>) -> Self {
        Self::new(label).variant(ButtonVariant::Destructive)
    }

    /// Creates a compact icon-only button using a native SF Symbol.
    pub fn icon_only(id: impl Into<ElementId>, symbol: impl Into<SfSymbol>) -> Self {
        Self {
            id: id.into(),
            label: None,
            variant: ButtonVariant::Borderless,
            size: ControlSize::Regular,
            icon: Some(symbol.into()),
            trailing_icon: None,
            shortcut: None,
            tooltip_text: None,
            disabled: false,
            selected: false,
            on_click: None,
        }
    }

    /// Overrides the automatic element ID (useful when multiple buttons share a label).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visual variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Displays a subtle keyboard shortcut glyph (e.g., `"⌘S"`).
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks the button as toggled/selected (useful for toolbar buttons).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Attaches a click handler.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Sizable for Button {
    fn with_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl Disableable for Button {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Tooltipable for Button {
    fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip_text = Some(text.into());
        self
    }
}

impl Iconable for Button {
    fn icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.icon = Some(symbol.into());
        self
    }

    fn trailing_icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.trailing_icon = Some(symbol.into());
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let metrics = theme.control_metrics(self.size);
        let is_active_window = window.is_window_active();
        let is_icon_only = self.label.is_none();

        let (bg, hover_bg, active_bg, fg, border_color, has_shadow) = match self.variant {
            ButtonVariant::Primary => {
                if !is_active_window && !self.disabled {
                    (
                        colors.control_bg,
                        colors.control_hover,
                        colors.control_active,
                        colors.label,
                        colors.control_border,
                        true,
                    )
                } else {
                    (
                        colors.accent,
                        colors.accent_hover,
                        colors.accent_active,
                        colors.accent_text,
                        colors.accent,
                        true,
                    )
                }
            }
            ButtonVariant::Secondary => (
                if self.selected {
                    colors.accent_soft
                } else {
                    colors.control_bg
                },
                colors.control_hover,
                colors.control_active,
                if self.selected {
                    colors.accent
                } else {
                    colors.label
                },
                colors.control_border,
                true,
            ),
            ButtonVariant::Borderless => (
                if self.selected {
                    colors.accent_soft
                } else {
                    gpui::transparent_black()
                },
                colors.control_hover,
                colors.control_active,
                if self.selected {
                    colors.accent
                } else {
                    colors.label
                },
                gpui::transparent_black(),
                false,
            ),
            ButtonVariant::Destructive => (
                colors.destructive,
                colors.destructive_hover,
                colors.destructive_hover,
                colors.accent_text,
                colors.destructive,
                true,
            ),
        };

        let mut el = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .h(metrics.height)
            .gap(metrics.gap)
            .rounded(metrics.radius)
            .bg(bg)
            .text_size(metrics.font_size)
            .text_color(fg)
            .font_weight(match self.variant {
                ButtonVariant::Primary | ButtonVariant::Destructive => FontWeight::MEDIUM,
                _ => FontWeight::NORMAL,
            });

        if is_icon_only {
            el = el.w(metrics.height);
        } else {
            el = el.px(metrics.padding_x);
        }

        if border_color.a > 0.0 {
            el = el.border_1().border_color(border_color);
        }

        if has_shadow && !self.disabled {
            el = el.shadow(theme.shadows.control.clone());
        }

        if let Some(tip) = self.tooltip_text {
            el = el.tooltip(crate::Tooltip::build(tip));
        }

        if self.disabled {
            el = el.opacity(0.45);
        } else {
            el = el
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(active_bg));
            if let Some(handler) = self.on_click {
                el = el.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
            }
        }

        if let Some(symbol) = self.icon {
            el = el.child(
                Icon::new(symbol)
                    .control_size(self.size)
                    .weight(if matches!(self.variant, ButtonVariant::Primary) {
                        SymbolWeight::Semibold
                    } else {
                        SymbolWeight::Regular
                    })
                    .color(fg),
            );
        }

        if let Some(label) = self.label {
            el = el.child(label);
        }

        if let Some(shortcut) = self.shortcut {
            let sc_color = gpui::hsla(fg.h, fg.s, fg.l, fg.a * 0.65);
            el = el.child(
                div()
                    .pl(px(2.0))
                    .text_size(px(11.0))
                    .text_color(sc_color)
                    .child(shortcut),
            );
        }

        if let Some(symbol) = self.trailing_icon {
            el = el.child(Icon::new(symbol).control_size(self.size).color(fg));
        }

        el
    }
}
