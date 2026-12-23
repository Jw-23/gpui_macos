//! Modular interactive component gallery for `gpui-macos`.

mod pages;
mod state;

use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, px, size};
use gpui_macos::prelude::*;
use gpui_platform::application;
use state::{GalleryApp, Page};

fn toggle_dark_mode(_app: &mut GalleryApp, _w: &mut Window, cx: &mut Context<GalleryApp>) {
    MacTheme::update_global(cx, |t| t.set_dark(!t.is_dark));
}

fn toggle_sidebar(app: &mut GalleryApp, _w: &mut Window, cx: &mut Context<GalleryApp>) {
    app.sidebar_collapsed = !app.sidebar_collapsed;
    cx.notify();
}

fn render_sidebar(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let collapsed = app.sidebar_collapsed;
    let entity = cx.entity().downgrade();

    let nav_item = |id: &'static str, label: &'static str, icon: SfSymbol, page: Page| {
        let e = entity.clone();
        SidebarItem::new(id, label)
            .icon(icon)
            .compact(collapsed)
            .selected(app.page == page)
            .on_click(move |_, cx| {
                let _ = e.update(cx, |this, cx| this.set_page(page, cx));
            })
    };

    let e_comp = entity.clone();
    let e_sys = entity.clone();

    Sidebar::new()
        .width(px(232.0))
        .collapsed(collapsed)
        .header(
            SearchField::new("sb-search", app.sidebar_search.clone())
                .placeholder("Filter components…"),
        )
        .section(
            SidebarSection::new("Components")
                .collapsed(app.sidebar_components_collapsed)
                .on_toggle(move |_, cx| {
                    let _ = e_comp.update(cx, |this, cx| {
                        this.sidebar_components_collapsed = !this.sidebar_components_collapsed;
                        cx.notify();
                    });
                })
                .item(nav_item(
                    "nav-tabs",
                    "Tabs & Settings",
                    SfSymbol::MacWindow,
                    Page::TabsAndSettings,
                ))
                .item(nav_item(
                    "nav-controls",
                    "Controls",
                    SfSymbol::Sliders,
                    Page::Controls,
                ))
                .item(nav_item(
                    "nav-inputs",
                    "Text & Inputs",
                    SfSymbol::Keyboard,
                    Page::TextInputs,
                ))
                .item(nav_item(
                    "nav-pickers",
                    "Date, Color & Files",
                    SfSymbol::Calendar,
                    Page::Pickers,
                ))
                .item(nav_item(
                    "nav-overlays",
                    "Overlays & Popups",
                    SfSymbol::Grid2x2,
                    Page::Overlays,
                ))
                .item(nav_item(
                    "nav-data",
                    "Layout & Data",
                    SfSymbol::ListBullet,
                    Page::LayoutAndData,
                )),
        )
        .section(
            SidebarSection::new("System")
                .collapsed(app.sidebar_system_collapsed)
                .on_toggle(move |_, cx| {
                    let _ = e_sys.update(cx, |this, cx| {
                        this.sidebar_system_collapsed = !this.sidebar_system_collapsed;
                        cx.notify();
                    });
                })
                .item(nav_item(
                    "nav-symbols",
                    "SF Symbols",
                    SfSymbol::Sparkles,
                    Page::Symbols,
                ))
                .item(nav_item(
                    "nav-appearance",
                    "Appearance",
                    SfSymbol::PaintPaletteFill,
                    Page::Appearance,
                )),
        )
        .footer(
            hstack()
                .gap(px(8.0))
                .justify_center()
                .child(Avatar::new("GM").size(px(26.0)).online(true))
                .child(if collapsed {
                    div()
                } else {
                    div().flex_1().text_size(px(12.0)).child("gpui-macos")
                }),
        )
}

impl Render for GalleryApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let is_dark = theme.is_dark;
        let font_family = theme.typography.font_family.clone();
        let preset_name = theme.preset.label();
        let e = cx.entity().downgrade();

        let (title, subtitle) = self.page.header();
        let page_content = match self.page {
            Page::TabsAndSettings => pages::tabs::render(self, cx).into_any_element(),
            Page::Controls => pages::controls::render(self, cx).into_any_element(),
            Page::TextInputs => pages::inputs::render(self, cx).into_any_element(),
            Page::Pickers => pages::pickers::render(self, cx).into_any_element(),
            Page::Overlays => pages::overlays::render(self, cx).into_any_element(),
            Page::LayoutAndData => pages::layout_data::render(self, cx).into_any_element(),
            Page::Symbols => pages::symbols::render(self, cx).into_any_element(),
            Page::Appearance => pages::appearance::render(self, cx).into_any_element(),
        };

        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .size_full()
            .bg(colors.window_bg)
            .text_color(colors.label)
            .font_family(font_family)
            .child(render_sidebar(self, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(
                        Titlebar::new(title)
                            .subtitle(subtitle)
                            .trailing(
                                Button::icon_only("toggle-sidebar", SfSymbol::SidebarLeft)
                                    .on_click(cx.bind_click(toggle_sidebar)),
                            )
                            .trailing(
                                Button::icon_only(
                                    "toggle-appearance",
                                    if is_dark {
                                        SfSymbol::SunMaxFill
                                    } else {
                                        SfSymbol::MoonFill
                                    },
                                )
                                .on_click(cx.bind_click(toggle_dark_mode)),
                            ),
                    )
                    .child(
                        div()
                            .id("gallery-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .p(px(24.0))
                            .child(
                                div().max_w(px(900.0)).child(
                                    PageTransition::new(
                                        format!("gallery-page-{:?}", self.page),
                                        page_content,
                                    )
                                    .kind(TransitionKind::SlideUp)
                                    .distance(8.0),
                                ),
                            ),
                    )
                    .child(
                        StatusBar::new("gpui-macos · 8 organized gallery pages")
                            .trailing(format!("Preset: {}", preset_name)),
                    ),
            );

        {
            let e1 = e.clone();
            let e2 = e.clone();
            root = root.child(
                Sheet::new("sheet-demo", "Export Workspace")
                    .open(self.show_sheet)
                    .on_dismiss(move |_, cx| {
                        let _ = e1.update(cx, |this, cx| {
                            this.show_sheet = false;
                            cx.notify();
                        });
                    })
                    .content(
                        div()
                            .text_size(px(13.0))
                            .text_color(colors.secondary_label)
                            .child("Choose your export format and destination folder."),
                    )
                    .footer(Button::primary("Done").on_click(move |_, cx| {
                        let _ = e2.update(cx, |this, cx| {
                            this.show_sheet = false;
                            cx.notify();
                        });
                    })),
            );
        }

        {
            let e1 = e.clone();
            let e2 = e.clone();
            root = root.child(
                AlertDialog::new("alert-demo", "Delete Selected Item?")
                    .open(self.show_alert)
                    .icon(SfSymbol::WarningFill)
                    .message("This action cannot be undone.")
                    .cancel_action("Cancel", move |_, cx| {
                        let _ = e1.update(cx, |this, cx| {
                            this.show_alert = false;
                            cx.notify();
                        });
                    })
                    .destructive_action("Delete", move |_, cx| {
                        let _ = e2.update(cx, |this, cx| {
                            this.show_alert = false;
                            cx.notify();
                        });
                    }),
            );
        }

        {
            let e1 = e.clone();
            let e2 = e.clone();
            let e3 = e.clone();
            root = root.child(
                CommandPalette::new("cp-demo")
                    .open(self.show_palette)
                    .on_dismiss(move |_, cx| {
                        let _ = e1.update(cx, |this, cx| {
                            this.show_palette = false;
                            cx.notify();
                        });
                    })
                    .item(
                        CommandItem::new("cmd-tabs", "Open Tabs & Settings")
                            .icon(SfSymbol::MacWindow)
                            .shortcut("⌘1")
                            .on_select(move |_, cx| {
                                let _ = e2.update(cx, |this, cx| {
                                    this.page = Page::TabsAndSettings;
                                    this.show_palette = false;
                                    cx.notify();
                                });
                            }),
                    )
                    .item(
                        CommandItem::new("cmd-dark", "Toggle Dark Mode")
                            .icon(SfSymbol::MoonFill)
                            .shortcut("⌘D")
                            .on_select(move |_, cx| {
                                MacTheme::update_global(cx, |t| t.set_dark(!t.is_dark));
                                let _ = e3.update(cx, |this, cx| {
                                    this.show_palette = false;
                                    cx.notify();
                                });
                            }),
                    ),
            );
        }

        root
    }
}

fn main() {
    application().run(|cx: &mut App| {
        gpui_macos::init(cx);
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1140.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui_macos::macos_titlebar_options()),
                ..Default::default()
            },
            |_, cx| cx.new(GalleryApp::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
