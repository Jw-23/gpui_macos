//! Native macOS `NSOpenPanel`/`NSSavePanel` helpers and inline [`FilePicker`] widget.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, PathPromptOptions,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol};
use gpui_macos_theme::ActiveTheme;

type PickHandler = Rc<dyn Fn(&PathBuf, &mut Window, &mut App) + 'static>;
type ClearHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Opens the native macOS file chooser (`NSOpenPanel`) and invokes `on_pick` with the chosen path.
pub fn prompt_open_file(cx: &mut App, on_pick: impl FnOnce(PathBuf, &mut App) + 'static) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Choose".into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = rx.await
            && let Some(first) = paths.into_iter().next()
        {
            cx.update(|cx| on_pick(first, cx));
        }
    })
    .detach();
}

/// Opens the native macOS folder chooser (`NSOpenPanel`) and invokes `on_pick` with the chosen folder.
pub fn prompt_open_folder(cx: &mut App, on_pick: impl FnOnce(PathBuf, &mut App) + 'static) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("Select Folder".into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = rx.await
            && let Some(first) = paths.into_iter().next()
        {
            cx.update(|cx| on_pick(first, cx));
        }
    })
    .detach();
}

/// Opens the native macOS save dialog (`NSSavePanel`).
pub fn prompt_save_file(
    cx: &mut App,
    directory: &Path,
    suggested_name: Option<&str>,
    on_pick: impl FnOnce(PathBuf, &mut App) + 'static,
) {
    let rx = cx.prompt_for_new_path(directory, suggested_name);
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(path))) = rx.await {
            cx.update(|cx| on_pick(path, cx));
        }
    })
    .detach();
}

/// Inline macOS file/folder picker control wired directly to native `NSOpenPanel`.
#[derive(IntoElement)]
pub struct FilePicker {
    id: ElementId,
    selected_path: Option<PathBuf>,
    placeholder: SharedString,
    directories: bool,
    on_pick: Option<PickHandler>,
    on_clear: Option<ClearHandler>,
}

impl FilePicker {
    /// Creates a new file picker control.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selected_path: None,
            placeholder: "No file selected…".into(),
            directories: false,
            on_pick: None,
            on_clear: None,
        }
    }

    /// When `true`, launches a folder chooser instead of a file chooser.
    pub fn directories(mut self, directories: bool) -> Self {
        self.directories = directories;
        self
    }

    /// Sets the currently selected path displayed in the pill.
    pub fn selected_path(mut self, path: Option<PathBuf>) -> Self {
        self.selected_path = path;
        self
    }

    /// Sets placeholder text when no path is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Called when the user selects a path from the native macOS panel.
    pub fn on_pick(mut self, handler: impl Fn(&PathBuf, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }

    /// Shows a clear button when a path is selected.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for FilePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let has_path = self.selected_path.is_some();
        let display = self
            .selected_path
            .as_ref()
            .and_then(|p| p.file_name().or_else(|| Some(p.as_os_str())))
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.placeholder.to_string());
        let dirs = self.directories;
        let base_id = self.id;

        let mut choose_btn = div()
            .id(ElementId::Name(format!("{:?}-choose", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .h(px(26.0))
            .px(px(12.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .shadow(theme.shadows.control.clone())
            .text_size(px(12.5))
            .text_color(colors.label)
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(if dirs { "Choose Folder…" } else { "Choose…" });

        if let Some(on_pick) = self.on_pick {
            choose_btn = choose_btn.on_click(move |_: &ClickEvent, window, cx| {
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: !dirs,
                    directories: dirs,
                    multiple: false,
                    prompt: Some(if dirs { "Select Folder" } else { "Choose" }.into()),
                });
                let cb = on_pick.clone();
                window
                    .spawn(cx, async move |cx| {
                        if let Ok(Ok(Some(paths))) = rx.await
                            && let Some(first) = paths.into_iter().next()
                        {
                            let _ = cx.update(|window, cx| cb(&first, window, cx));
                        }
                    })
                    .detach();
            });
        }

        let mut path_box = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .flex_1()
            .min_w(px(160.0))
            .h(px(26.0))
            .px(px(9.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .child(
                Icon::new(if dirs {
                    SfSymbol::FolderFill
                } else {
                    SfSymbol::DocText
                })
                .point_size(px(12.5))
                .color(if has_path {
                    colors.accent
                } else {
                    colors.tertiary_label
                }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.5))
                    .text_color(if has_path {
                        colors.label
                    } else {
                        colors.tertiary_label
                    })
                    .child(display),
            );

        if has_path
            && let Some(clear) = self.on_clear
        {
            path_box = path_box.child(
                div()
                    .id(ElementId::Name(format!("{:?}-fclear", base_id).into()))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| clear(window, cx))
                    .child(
                        Icon::new(SfSymbol::XmarkCircleFill)
                            .point_size(px(12.0))
                            .color(colors.tertiary_label),
                    ),
            );
        }

        div()
            .id(base_id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .child(path_box)
            .child(choose_btn)
    }
}
