//! Collapsible macOS [`DisclosureGroup`] / accordion section.

use std::f32::consts::FRAC_PI_2;

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, SpringAnimation,
    StatefulInteractiveElement, Styled, Transformation, Window, div, px, radians, svg,
};
use gpui_macos_core::{AnimatedPresence, TransitionKind};
use gpui_macos_theme::ActiveTheme;

const CHEVRON_RIGHT_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M9 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Expandable content group with a spring-rotated chevron and animated enter/exit body.
#[derive(IntoElement)]
pub struct DisclosureGroup {
    id: ElementId,
    title: SharedString,
    expanded: bool,
    content: Option<AnyElement>,
    on_toggle: Option<ToggleHandler>,
}

impl DisclosureGroup {
    /// Creates a new disclosure group.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, expanded: bool) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            expanded,
            content: None,
            on_toggle: None,
        }
    }

    /// Sets the collapsible body element.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Called with the next `expanded` state when clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for DisclosureGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let motion = theme.motion;
        let next = !self.expanded;
        let base_id = self.id;

        let chevron_id = ElementId::Name(format!("{:?}-chevron", base_id).into());
        let target_angle = if self.expanded { FRAC_PI_2 } else { 0.0_f32 };
        let chevron_color = colors.secondary_label;

        let chevron = svg()
            .data(CHEVRON_RIGHT_SVG)
            .size(px(12.0))
            .text_color(chevron_color)
            .flex_shrink_0()
            .with_spring(
                chevron_id,
                SpringAnimation::new(motion.spring_snappy).to(target_angle),
                |el, angle| el.with_transformation(Transformation::rotate(radians(angle))),
            );

        let mut header = div()
            .id(base_id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .py(px(6.0))
            .px(px(8.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(chevron)
            .child(
                div()
                    .text_size(theme.typography.body)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(handler) = self.on_toggle {
            header = header.on_click(move |_: &ClickEvent, window, cx| handler(&next, window, cx));
        }

        let mut outer = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline)
            .p(px(6.0))
            .overflow_hidden()
            .child(header);

        if let Some(content) = self.content {
            let body_id = ElementId::Name(format!("{:?}-body", base_id).into());
            outer = outer.child(
                AnimatedPresence::new(
                    body_id,
                    self.expanded,
                    div().px(px(22.0)).pb(px(10.0)).pt(px(4.0)).child(content),
                )
                .kind(TransitionKind::SlideDown)
                .distance(6.0)
                .enter_duration(motion.duration_normal)
                .exit_duration(motion.duration_fast),
            );
        }

        outer
    }
}
