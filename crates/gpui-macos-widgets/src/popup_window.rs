//! Helper for opening detached floating macOS auxiliary popup windows.

use gpui::{
    App, Bounds, Entity, Render, Size, TaskExt, TitlebarOptions, Window, WindowBounds, WindowKind,
    WindowOptions, point, px, size,
};

/// Configuration for [`open_popup_window`].
#[derive(Debug, Clone)]
pub struct PopupWindowOptions {
    /// Logical window size.
    pub size: Size<gpui::Pixels>,
    /// Optional window title (hidden if transparent titlebar is used).
    pub title: Option<String>,
}

impl Default for PopupWindowOptions {
    fn default() -> Self {
        Self {
            size: size(px(360.0), px(240.0)),
            title: None,
        }
    }
}

/// Opens a detached floating macOS popup window centered on screen.
pub fn open_popup_window<V: Render + 'static>(
    cx: &mut App,
    options: PopupWindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) {
    let bounds = Bounds::centered(None, options.size, cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            kind: WindowKind::PopUp,
            titlebar: Some(TitlebarOptions {
                title: options.title.map(Into::into),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.0), px(12.0))),
            }),
            ..Default::default()
        },
        build,
    )
    .detach_and_log_err(cx);
}
