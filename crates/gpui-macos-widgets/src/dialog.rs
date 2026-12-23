//! Modal macOS [`Sheet`] and [`AlertDialog`] overlays with enter/exit animations.

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    ease_in_out, ease_out_quint, px,
};
use gpui_macos_core::{Backdrop, PresencePhase, PresenceTracker, TransitionKind, transition_metrics};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type VoidHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Helper computing modal presence `(mounted, opacity, card_offset_px)` and scheduling frames.
pub(crate) fn step_modal_presence(
    id: &ElementId,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> (bool, f32, f32) {
    let motion = cx.theme().motion;
    let reduce = cx.reduce_motion();
    let enter_dur = if reduce {
        Duration::ZERO
    } else {
        motion.duration_page
    };
    let exit_dur = if reduce {
        Duration::ZERO
    } else {
        motion.duration_exit
    };

    let now = Instant::now();
    let state = window.use_keyed_state(
        ElementId::Name(format!("{:?}-modal-presence", id).into()),
        cx,
        |_, _| PresenceTracker::new(open, now),
    );

    let (mounted, animating, phase, raw_progress) = state.update(cx, |tracker, _| {
        tracker.sync(open, now, enter_dur, exit_dur);
        (
            tracker.is_mounted(),
            tracker.is_animating(),
            tracker.phase(),
            tracker.progress(),
        )
    });

    if !mounted {
        return (false, 0.0, 0.0);
    }

    if animating {
        window.request_animation_frame();
    }

    let eased = match phase {
        PresencePhase::Entering => ease_out_quint()(raw_progress),
        PresencePhase::Exiting => ease_in_out(raw_progress),
        PresencePhase::Visible => 1.0,
        PresencePhase::Hidden => 0.0,
    };
    let (opacity, offset) = transition_metrics(TransitionKind::SlideUp, eased, 16.0);
    (true, opacity, offset)
}

/// Centered modal macOS sheet overlay with dimmed backdrop and enter/exit animations.
#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    open: bool,
    title: SharedString,
    content: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_dismiss: Option<VoidHandler>,
}

impl Sheet {
    /// Creates a new modal sheet (visible by default; pass [`.open(...)`](Self::open) to animate
    /// both enter and exit).
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: true,
            title: title.into(),
            content: None,
            footer: None,
            on_dismiss: None,
        }
    }

    /// Controls visibility with enter/exit animation.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the body content of the sheet.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Sets the trailing button row in the sheet footer.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Called when clicking outside the sheet.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (mounted, opacity, offset_y) = step_modal_presence(&self.id, self.open, window, cx);
        if !mounted {
            return div().into_any_element();
        }

        let theme = cx.theme();
        let colors = theme.colors;

        let mut backdrop = Backdrop::new(ElementId::Name(format!("{:?}-scrim", self.id).into()));
        if let Some(dismiss) = self.on_dismiss {
            backdrop = backdrop.on_click(dismiss);
        }

        let mut card = div()
            .id(self.id)
            .flex()
            .flex_col()
            .w(px(440.0))
            .mt(px(offset_y))
            .opacity(opacity)
            .rounded(theme.radii.sheet)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.popover.clone())
            .overflow_hidden()
            .child(
                div()
                    .px(px(20.0))
                    .py(px(14.0))
                    .border_b_1()
                    .border_color(colors.separator)
                    .text_size(theme.typography.title3)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(content) = self.content {
            card = card.child(div().p(px(20.0)).child(content));
        }

        if let Some(footer) = self.footer {
            card = card.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .px(px(20.0))
                    .py(px(12.0))
                    .border_t_1()
                    .border_color(colors.separator)
                    .child(footer),
            );
        }

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(div().absolute().inset_0().opacity(opacity).child(backdrop))
            .child(card)
            .into_any_element()
    }
}

/// Native-style macOS alert dialog with centered SF Symbol icon, title, message, and actions.
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    open: bool,
    icon: SfSymbol,
    title: SharedString,
    message: SharedString,
    cancel_label: SharedString,
    confirm_label: SharedString,
    destructive: bool,
    on_cancel: Option<VoidHandler>,
    on_confirm: Option<VoidHandler>,
}

impl AlertDialog {
    /// Creates a new alert dialog (visible by default; pass [`.open(...)`](Self::open) to animate
    /// both enter and exit).
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: true,
            icon: SfSymbol::WarningFill,
            title: title.into(),
            message: SharedString::default(),
            cancel_label: "Cancel".into(),
            confirm_label: "OK".into(),
            destructive: false,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// Controls visibility with enter/exit animation.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the alert SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Sets informative body text.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// Configures the cancel button.
    pub fn cancel_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel_label = label.into();
        self.on_cancel = Some(Box::new(handler));
        self
    }

    /// Configures the primary confirm button.
    pub fn confirm_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.confirm_label = label.into();
        self.destructive = false;
        self.on_confirm = Some(Box::new(handler));
        self
    }

    /// Configures a destructive (red) confirm button.
    pub fn destructive_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.confirm_label = label.into();
        self.destructive = true;
        self.on_confirm = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (mounted, opacity, offset_y) = step_modal_presence(&self.id, self.open, window, cx);
        if !mounted {
            return div().into_any_element();
        }

        let theme = cx.theme();
        let colors = theme.colors;
        let icon_color = if self.destructive {
            colors.destructive
        } else {
            colors.warning
        };

        let mut cancel_btn = div()
            .id(ElementId::Name(format!("{:?}-cancel", self.id).into()))
            .flex()
            .items_center()
            .justify_center()
            .flex_1()
            .h(px(28.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .text_size(px(13.0))
            .text_color(colors.label)
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(self.cancel_label);

        if let Some(on_cancel) = self.on_cancel {
            cancel_btn = cancel_btn.on_click(move |_: &ClickEvent, window, cx| {
                on_cancel(window, cx);
            });
        }

        let confirm_bg = if self.destructive {
            colors.destructive
        } else {
            colors.accent
        };

        let mut confirm_btn = div()
            .id(ElementId::Name(format!("{:?}-confirm", self.id).into()))
            .flex()
            .items_center()
            .justify_center()
            .flex_1()
            .h(px(28.0))
            .rounded(px(7.0))
            .bg(confirm_bg)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors.accent_text)
            .cursor_pointer()
            .child(self.confirm_label);

        if let Some(on_confirm) = self.on_confirm {
            confirm_btn = confirm_btn.on_click(move |_: &ClickEvent, window, cx| {
                on_confirm(window, cx);
            });
        }

        let card = div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .w(px(290.0))
            .mt(px(offset_y))
            .opacity(opacity)
            .p(px(20.0))
            .rounded(theme.radii.sheet)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.popover.clone())
            .child(
                Icon::new(self.icon)
                    .point_size(px(36.0))
                    .weight(SymbolWeight::Regular)
                    .color(icon_color),
            )
            .child(
                div()
                    .text_size(theme.typography.title3)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(self.title),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(colors.secondary_label)
                    .child(self.message),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .w_full()
                    .pt(px(6.0))
                    .child(cancel_btn)
                    .child(confirm_btn),
            );

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(opacity)
                    .child(Backdrop::new("alert-backdrop")),
            )
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_and_alert_open_builder() {
        let s = Sheet::new("s1", "Export");
        assert!(s.open);
        assert!(!s.open(false).open);

        let a = AlertDialog::new("a1", "Delete?");
        assert!(a.open);
        assert!(!a.open(false).open);
    }
}
