//! Native macOS segmented control (`NSSegmentedControl`).

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::Sizable;
use gpui_macos_theme::{ActiveTheme, ControlSize};

type SegmentChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Horizontal segmented selector with raised active pill.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    items: Vec<SharedString>,
    selected: usize,
    size: ControlSize,
    on_change: Option<SegmentChangeHandler>,
}

impl SegmentedControl {
    /// Creates a new segmented control.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            size: ControlSize::Regular,
            on_change: None,
        }
    }

    /// Populates the segments from an iterator of labels.
    pub fn items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the active segment index.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Called with the newly selected segment index.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Sizable for SegmentedControl {
    fn with_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let metrics = theme.control_metrics(self.size);
        let item_radius = metrics.radius - px(2.0);
        let base_id = self.id;

        let mut track = div()
            .id(base_id.clone())
            .flex()
            .flex_row()
            .items_center()
            .h(metrics.height)
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(metrics.radius)
            .bg(colors.track_bg);

        for (idx, label) in self.items.into_iter().enumerate() {
            let is_selected = idx == self.selected;
            let on_change = self.on_change.clone();
            let seg_id = ElementId::Name(format!("{:?}-seg-{}", base_id, idx).into());

            let mut seg = div()
                .id(seg_id)
                .flex()
                .items_center()
                .justify_center()
                .h_full()
                .px(metrics.padding_x)
                .rounded(item_radius)
                .text_size(metrics.font_size)
                .cursor_pointer()
                .text_color(if is_selected {
                    colors.label
                } else {
                    colors.secondary_label
                })
                .font_weight(if is_selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .child(label);

            if is_selected {
                seg = seg
                    .bg(colors.control_bg)
                    .shadow(theme.shadows.control.clone());
            } else {
                seg = seg.hover(move |s| s.text_color(colors.label));
            }

            if let Some(handler) = on_change {
                seg = seg.on_click(move |_: &ClickEvent, window, cx| handler(&idx, window, cx));
            }

            track = track.child(seg);
        }

        track
    }
}
