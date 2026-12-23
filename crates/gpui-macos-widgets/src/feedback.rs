//! Feedback widgets: [`Tooltip`], [`Toast`], [`Banner`], and [`Spinner`].

use gpui::{
    Animation, AnimationExt, AnyView, App, AppContext, ClickEvent, Context, ElementId, FontWeight,
    Hsla, InteractiveElement, IntoElement, ParentElement, Render, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, TimedTransformation, Transformation, Window, div, hsla,
    pulsating_between, px, svg,
};
use gpui_macos_core::{AnimatedPresence, Sizable, TransitionKind};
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

/// Transient macOS notification [`Toast`] with enter/exit transitions.
#[derive(IntoElement)]
pub struct Toast {
    id: ElementId,
    open: bool,
    variant: ToastVariant,
    title: SharedString,
    message: Option<SharedString>,
    on_dismiss: Option<DismissHandler>,
}

impl Toast {
    /// Creates a new toast notification (visible by default; use [`.open(...)`](Self::open)
    /// to animate both entrance and exit).
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: true,
            variant: ToastVariant::Info,
            title: title.into(),
            message: None,
            on_dismiss: None,
        }
    }

    /// Controls visibility with smooth enter and exit animations.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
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
        let motion = theme.motion;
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

        let presence_id = ElementId::Name(format!("{:?}-toast-presence", self.id).into());
        AnimatedPresence::new(presence_id, self.open, card)
            .kind(TransitionKind::SlideUp)
            .distance(10.0)
            .enter_duration(motion.duration_normal)
            .exit_duration(motion.duration_exit)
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

/// Formats a hex color string `#rrggbb` from an [`Hsla`] value.
fn hsla_to_hex(color: Hsla) -> String {
    let rgb = color.to_rgb();
    let r = (rgb.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgb.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgb.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Builds the SVG markup for [`Spinner`] with distinct track ring and accent arc colors.
pub fn spinner_svg_markup(track_hex: &str, arc_hex: &str, track_opacity: f32) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9.5" fill="none" stroke="{track_hex}" stroke-opacity="{track_opacity:.2}" stroke-width="2.5"/><path d="M12 2.5A9.5 9.5 0 0 1 21.5 12" fill="none" stroke="{arc_hex}" stroke-width="2.5" stroke-linecap="round"/></svg>"#
    )
}

/// Compact macOS circular activity indicator (`NSProgressIndicator`) with GPU-accelerated rotation.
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
        let theme = cx.theme();
        let colors = theme.colors;
        let period = theme.motion.spinner_period;
        let diameter = match self.size {
            ControlSize::Mini => px(12.0),
            ControlSize::Small => px(14.0),
            ControlSize::Regular => px(16.0),
            ControlSize::Large => px(22.0),
        };

        let track_hex = hsla_to_hex(colors.track_bg);
        let arc_hex = hsla_to_hex(colors.accent);
        let markup = spinner_svg_markup(&track_hex, &arc_hex, colors.track_bg.a.clamp(0.18, 1.0));

        let el = svg()
            .data(markup.as_bytes())
            .size(diameter)
            .flex_shrink_0();

        if cx.reduce_motion() {
            el
        } else {
            el.with_timed_transformation(TimedTransformation::rotation(
                period,
                Transformation::default(),
            ))
        }
    }
}

/// Loading placeholder block (`Skeleton`) with synced breathing pulse animation.
#[derive(IntoElement)]
pub struct Skeleton {
    id: Option<ElementId>,
    width: gpui::Pixels,
    height: gpui::Pixels,
    radius: gpui::Pixels,
}

impl Skeleton {
    /// Creates a rectangular skeleton placeholder with explicit dimensions.
    pub fn rect(width: impl Into<gpui::Pixels>, height: impl Into<gpui::Pixels>) -> Self {
        Self {
            id: None,
            width: width.into(),
            height: height.into(),
            radius: px(6.0),
        }
    }

    /// Creates a single-line text skeleton placeholder.
    pub fn line(width: impl Into<gpui::Pixels>) -> Self {
        Self::rect(width, px(12.0)).rounded(px(4.0))
    }

    /// Creates a circular skeleton placeholder (e.g., for avatars).
    pub fn circle(diameter: impl Into<gpui::Pixels>) -> Self {
        let d = diameter.into();
        Self {
            id: None,
            width: d,
            height: d,
            radius: d,
        }
    }

    /// Sets an explicit element ID for the pulse animation.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Overrides the corner radius.
    pub fn rounded(mut self, radius: impl Into<gpui::Pixels>) -> Self {
        self.radius = radius.into();
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let period = theme.motion.skeleton_period;
        let anim_id = self
            .id
            .unwrap_or_else(|| ElementId::Name("skeleton-pulse".into()));

        div()
            .w(self.width)
            .h(self.height)
            .rounded(self.radius)
            .bg(colors.track_bg)
            .flex_shrink_0()
            .with_animation(
                anim_id,
                Animation::new(period)
                    .repeat_synced()
                    .with_easing(pulsating_between(0.45, 0.85))
                    .with_max_fps(30.0),
                |el, alpha| el.opacity(alpha),
            )
    }
}

/// Centered error state view symmetric to [`EmptyState`](crate::EmptyState).
#[derive(IntoElement)]
pub struct ErrorState {
    id: ElementId,
    icon: SfSymbol,
    title: SharedString,
    description: Option<SharedString>,
    retry_label: SharedString,
    on_retry: Option<DismissHandler>,
}

impl ErrorState {
    /// Creates an error state with a default warning icon and title.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: SfSymbol::WarningFill,
            title: title.into(),
            description: None,
            retry_label: "Try Again".into(),
            on_retry: None,
        }
    }

    /// Overrides the SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Sets optional secondary description text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a retry button label and click handler.
    pub fn on_retry(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.retry_label = label.into();
        self.on_retry = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ErrorState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut col = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .py(px(28.0))
            .px(px(20.0))
            .child(
                Icon::new(self.icon)
                    .point_size(px(28.0))
                    .color(colors.destructive),
            )
            .child(
                div()
                    .text_size(theme.typography.title1)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(desc) = self.description {
            col = col.child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.secondary_label)
                    .child(desc),
            );
        }

        if let Some(on_retry) = self.on_retry {
            col = col.child(
                div()
                    .id(ElementId::Name(format!("{:?}-retry", self.id).into()))
                    .mt(px(4.0))
                    .px(px(14.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(colors.control_bg)
                    .border_1()
                    .border_color(colors.control_border)
                    .text_size(theme.typography.body)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.label)
                    .cursor_pointer()
                    .hover(move |s| s.bg(colors.control_hover))
                    .on_click(move |_: &ClickEvent, window, cx| on_retry(window, cx))
                    .child(self.retry_label),
            );
        }

        col
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_builders_set_expected_geometry() {
        let line = Skeleton::line(px(120.0));
        assert_eq!(line.width, px(120.0));
        assert_eq!(line.height, px(12.0));
        assert_eq!(line.radius, px(4.0));

        let circle = Skeleton::circle(px(32.0));
        assert_eq!(circle.width, px(32.0));
        assert_eq!(circle.height, px(32.0));
        assert_eq!(circle.radius, px(32.0));

        let rect = Skeleton::rect(px(200.0), px(80.0)).rounded(px(10.0));
        assert_eq!(rect.width, px(200.0));
        assert_eq!(rect.height, px(80.0));
        assert_eq!(rect.radius, px(10.0));
    }

    #[test]
    fn error_state_builders_configure_fields() {
        let state = ErrorState::new("err-load", "Failed to load")
            .icon(SfSymbol::ErrorFill)
            .description("Check your network connection.");
        assert_eq!(state.title.as_ref(), "Failed to load");
        assert_eq!(
            state.description.as_deref(),
            Some("Check your network connection.")
        );
        assert_eq!(state.icon, SfSymbol::ErrorFill);
        assert!(state.on_retry.is_none());
    }

    #[test]
    fn spinner_svg_keeps_distinct_track_and_arc_colors() {
        let svg = spinner_svg_markup("#cccccc", "#007aff", 0.35);
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains(r##"stroke="#cccccc""##));
        assert!(svg.contains(r#"stroke-opacity="0.35""#));
        assert!(svg.contains(r##"stroke="#007aff""##));
    }

    #[test]
    fn hsla_to_hex_formats_primary_colors() {
        assert_eq!(hsla_to_hex(gpui::white()), "#ffffff");
        assert_eq!(hsla_to_hex(gpui::black()), "#000000");
    }

    #[test]
    fn toast_open_defaults_true_and_toggles() {
        let t = Toast::new("t1", "Saved");
        assert!(t.open);
        let closed = t.open(false);
        assert!(!closed.open);
    }
}
