//! Feedback widgets: [`Tooltip`], [`Toast`], [`Banner`], and [`Spinner`].

use gpui::{
    AnyView, App, AppContext, ClickEvent, Context, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, div, hsla, px,
};
use gpui_macos_core::Sizable;
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::{ActiveTheme, ControlSize};

/// Semantic variant for [`Toast`] and [`Banner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    /// Informational message.
    #[default]
    Info,
    /// Success confirmation.
    Success,
    /// Warning message.
    Warning,
    /// Error / failure message.
    Error,
}

impl ToastVariant {
    const fn icon(self) -> SfSymbol {
        match self {
            Self::Info => SfSymbol::InfoCircle,
            Self::Success => SfSymbol::CheckmarkCircleFill,
            Self::Warning => SfSymbol::WarningFill,
            Self::Error => SfSymbol::ErrorFill,
        }
    }
}

/// Compact macOS hover [`Tooltip`] capsule.
#[derive(IntoElement)]
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    /// Creates a tooltip with the given text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }

    /// Builds a GPUI tooltip [`AnyView`] suitable for `.tooltip(...)` hover builders.
    pub fn build(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        move |_window, cx| {
            let text = text.clone();
            cx.new(|_| TooltipView { text }).into()
        }
    }
}

struct TooltipView {
    text: SharedString,
}

impl Render for TooltipView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tooltip::render_box(self.text.clone(), cx)
    }
}

impl Tooltip {
    fn render_box(text: SharedString, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(6.0))
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.control.clone())
            .text_size(px(11.0))
            .text_color(colors.label)
            .child(text)
    }
}

impl RenderOnce for Tooltip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        Self::render_box(self.text, cx)
    }
}

type DismissHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Transient macOS notification [`Toast`].
#[derive(IntoElement)]
pub struct Toast {
    id: ElementId,
    variant: ToastVariant,
    title: SharedString,
    message: Option<SharedString>,
    on_dismiss: Option<DismissHandler>,
}

impl Toast {
    /// Creates a new toast notification.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            variant: ToastVariant::Info,
            title: title.into(),
            message: None,
            on_dismiss: None,
        }
    }

    /// Sets the semantic variant.
    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets optional secondary description text.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Shows a dismiss button (`xmark`).
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Toast {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let tint = match self.variant {
            ToastVariant::Info => colors.accent,
            ToastVariant::Success => colors.success,
            ToastVariant::Warning => colors.warning,
            ToastVariant::Error => colors.destructive,
        };

        let mut text_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(2.0))
            .child(
                div()
                    .text_size(theme.typography.body)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(msg) = self.message {
            text_col = text_col.child(
                div()
                    .text_size(px(11.5))
                    .text_color(colors.secondary_label)
                    .child(msg),
            );
        }

        let mut card = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .min_w(px(280.0))
            .px(px(14.0))
            .py(px(10.0))
            .rounded(theme.radii.popover)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.popover.clone())
            .child(
                Icon::new(self.variant.icon())
                    .point_size(px(16.0))
                    .color(tint),
            )
            .child(text_col);

        if let Some(dismiss) = self.on_dismiss {
            card = card.child(
                div()
                    .id(ElementId::Name(format!("{:?}-dismiss", self.id).into()))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| dismiss(window, cx))
                    .child(
                        Icon::new(SfSymbol::Xmark)
                            .point_size(px(10.0))
                            .weight(SymbolWeight::Semibold)
                            .color(colors.secondary_label),
                    ),
            );
        }

        card
    }
}

/// Persistent inline status [`Banner`] for forms and editors.
#[derive(IntoElement)]
pub struct Banner {
    variant: ToastVariant,
    message: SharedString,
}

impl Banner {
    /// Creates an inline banner.
    pub fn new(variant: ToastVariant, message: impl Into<SharedString>) -> Self {
        Self {
            variant,
            message: message.into(),
        }
    }
}

impl RenderOnce for Banner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let tint = match self.variant {
            ToastVariant::Info => colors.accent,
            ToastVariant::Success => colors.success,
            ToastVariant::Warning => colors.warning,
            ToastVariant::Error => colors.destructive,
        };
        let bg = hsla(tint.h, tint.s, tint.l, 0.12);

        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(8.0))
            .w_full()
            .min_w_0()
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(8.0))
            .bg(bg)
            .border_1()
            .border_color(hsla(tint.h, tint.s, tint.l, 0.25))
            .text_size(px(12.5))
            .text_color(colors.label)
            .child(
                div().pt(px(1.0)).flex_shrink_0().child(
                    Icon::new(self.variant.icon())
                        .point_size(px(14.0))
                        .color(tint),
                ),
            )
            .child(div().flex_1().min_w_0().child(self.message))
    }
}

/// Compact macOS circular activity indicator (`NSProgressIndicator`).
#[derive(IntoElement)]
pub struct Spinner {
    size: ControlSize,
}

impl Spinner {
    /// Creates a regular-sized spinner.
    pub fn new() -> Self {
        Self {
            size: ControlSize::Regular,
        }
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Sizable for Spinner {
    fn with_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let diameter = match self.size {
            ControlSize::Mini => px(12.0),
            ControlSize::Small => px(14.0),
            ControlSize::Regular => px(16.0),
            ControlSize::Large => px(22.0),
        };

        div()
            .size(diameter)
            .rounded_full()
            .border_2()
            .border_color(colors.track_bg)
            .border_t_2()
            .border_color(colors.accent)
            .flex_shrink_0()
    }
}
