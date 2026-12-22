//! Two-pane horizontal or vertical [`SplitView`] layout.

use gpui::{AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div, px};
use gpui_macos_theme::ActiveTheme;

/// Orientation of a [`SplitView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitAxis {
    /// Side-by-side left/right panes.
    #[default]
    Horizontal,
    /// Stacked top/bottom panes.
    Vertical,
}

/// Clean macOS split pane container with a 1px hairline divider.
#[derive(IntoElement)]
pub struct SplitView {
    axis: SplitAxis,
    first_size: Pixels,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
}

impl SplitView {
    /// Creates a horizontal split view.
    pub fn horizontal() -> Self {
        Self {
            axis: SplitAxis::Horizontal,
            first_size: px(220.0),
            first: None,
            second: None,
        }
    }

    /// Creates a vertical split view.
    pub fn vertical() -> Self {
        Self {
            axis: SplitAxis::Vertical,
            first_size: px(160.0),
            first: None,
            second: None,
        }
    }

    /// Sets the fixed size of the leading/top pane.
    pub fn first_size(mut self, size: impl Into<Pixels>) -> Self {
        self.first_size = size.into();
        self
    }

    /// Sets the leading/top pane element.
    pub fn first(mut self, element: impl IntoElement) -> Self {
        self.first = Some(element.into_any_element());
        self
    }

    /// Sets the trailing/bottom pane element.
    pub fn second(mut self, element: impl IntoElement) -> Self {
        self.second = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for SplitView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let separator = cx.theme().colors.separator;

        match self.axis {
            SplitAxis::Horizontal => {
                let mut root = div().flex().flex_row().size_full().min_w_0().min_h_0();
                if let Some(first) = self.first {
                    root = root.child(
                        div()
                            .w(self.first_size)
                            .h_full()
                            .flex_shrink_0()
                            .child(first),
                    );
                }
                root = root.child(div().w(px(1.0)).h_full().bg(separator).flex_shrink_0());
                if let Some(second) = self.second {
                    root = root.child(div().flex_1().h_full().min_w_0().child(second));
                }
                root
            }
            SplitAxis::Vertical => {
                let mut root = div().flex().flex_col().size_full().min_w_0().min_h_0();
                if let Some(first) = self.first {
                    root = root.child(
                        div()
                            .h(self.first_size)
                            .w_full()
                            .flex_shrink_0()
                            .child(first),
                    );
                }
                root = root.child(div().h(px(1.0)).w_full().bg(separator).flex_shrink_0());
                if let Some(second) = self.second {
                    root = root.child(div().flex_1().w_full().min_h_0().child(second));
                }
                root
            }
        }
    }
}
