//! Shared state and navigation page enum for the `gpui-macos` component gallery.

use std::path::PathBuf;

use gpui::{Context, Entity};
use gpui_macos::prelude::*;

/// Top-level pages shown in the gallery sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// TabView styles (`Settings`, `Document`, `Underline`, `Segmented`).
    TabsAndSettings,
    /// Buttons, toggles, steppers, checkboxes, radios, sliders, progress, badges.
    Controls,
    /// Text inputs, password reveal, search bar, combo box, select, tokens.
    TextInputs,
    /// DatePicker, TimePicker, ColorPicker, and native FilePicker/FolderPicker.
    Pickers,
    /// Popover, detached PopupWindow, Sheet, AlertDialog, Menu, CommandPalette, Tooltip, Toast.
    Overlays,
    /// Breadcrumb, DisclosureGroup, SplitView, TreeView, TableView, List, Inspector, EmptyState.
    LayoutAndData,
    /// Interactive native SF Symbols browser.
    Symbols,
    /// Live Light/Dark, Tahoe/Sequoia, Glass mode, and Accent Color settings.
    Appearance,
}

impl Page {
    /// Returns `(title, subtitle)` displayed in the unified `Titlebar`.
    pub const fn header(self) -> (&'static str, &'static str) {
        match self {
            Self::TabsAndSettings => (
                "Tabs & Settings",
                "Settings icon tabs, Document tabs, Underline, and Segmented styles",
            ),
            Self::Controls => (
                "Controls",
                "Buttons, toggles, steppers, checkboxes, radios, sliders, and indicators",
            ),
            Self::TextInputs => (
                "Text & Inputs",
                "TextField, PasswordField, SearchField, TextArea, TokenField, and Select",
            ),
            Self::Pickers => (
                "Date, Color & Files",
                "DatePicker (Compact & Graphical), TimePicker, ColorPicker, and native NSOpenPanel",
            ),
            Self::Overlays => (
                "Overlays & Popups",
                "Popover, detached PopupWindow, Sheet, AlertDialog, Menu, CommandPalette, Toast",
            ),
            Self::LayoutAndData => (
                "Layout & Data",
                "Breadcrumb, DisclosureGroup, SplitView, TreeView, TableView, List, Inspector",
            ),
            Self::Symbols => (
                "SF Symbols",
                "Genuine system symbols rendered at Retina scale via AppKit",
            ),
            Self::Appearance => (
                "Appearance",
                "Live Tahoe / Sequoia presets, Light & Dark, and Accent Colors",
            ),
        }
    }
}

/// Interactive state backing the gallery application.
pub struct GalleryApp {
    pub page: Page,
    pub sidebar_collapsed: bool,
    pub sidebar_components_collapsed: bool,
    pub sidebar_system_collapsed: bool,
    // Tabs state
    pub settings_tab: usize,
    pub doc_tab: usize,
    pub underline_tab: usize,
    pub pill_tab: usize,
    pub startup_page_idx: usize,
    pub startup_popup_open: bool,
    // Controls state
    pub auto_save: bool,
    pub notifications: bool,
    pub check_a: CheckboxState,
    pub radio_idx: usize,
    pub seg_idx: usize,
    pub slider_value: f32,
    pub stepper_value: i32,
    pub toolbar_selected: bool,
    // Text inputs state
    pub sidebar_search: Entity<TextInputState>,
    pub name_input: Entity<TextInputState>,
    pub password_input: Entity<TextInputState>,
    pub search_input: Entity<TextInputState>,
    pub notes_input: Entity<TextInputState>,
    pub password_revealed: bool,
    pub popup_open: bool,
    pub popup_selected: usize,
    pub tokens: Vec<String>,
    // Pickers state
    pub selected_date: MacDate,
    pub date_popover_open: bool,
    pub selected_time: MacTime,
    pub picked_file: Option<PathBuf>,
    pub picked_folder: Option<PathBuf>,
    // Overlays state
    pub show_popover: bool,
    pub show_sheet: bool,
    pub show_alert: bool,
    pub show_palette: bool,
    pub show_toast: bool,
    // Layout & Data state
    pub disclosure_open: bool,
    pub tree_expanded: bool,
    pub selected_list_idx: usize,
    pub selected_table_row: Option<usize>,
    pub table_sort_asc: bool,
    // SF Symbols browser state
    pub symbol_mode_idx: usize,
    pub symbol_weight_idx: usize,
    pub symbol_var_value: f32,
}

impl GalleryApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::TabsAndSettings,
            sidebar_collapsed: false,
            sidebar_components_collapsed: false,
            sidebar_system_collapsed: false,
            settings_tab: 0,
            doc_tab: 0,
            underline_tab: 0,
            pill_tab: 0,
            startup_page_idx: 0,
            startup_popup_open: false,
            auto_save: true,
            notifications: false,
            check_a: CheckboxState::Indeterminate,
            radio_idx: 0,
            seg_idx: 0,
            slider_value: 0.65,
            stepper_value: 4,
            toolbar_selected: false,
            sidebar_search: cx.new(|cx| TextInputState::new("", cx)),
            name_input: cx.new(|cx| TextInputState::new("Junwei", cx)),
            password_input: cx.new(|cx| TextInputState::new("hunter2-macos", cx)),
            search_input: cx.new(|cx| TextInputState::new("", cx)),
            notes_input: cx.new(|cx| {
                TextInputState::multiline(
                    "Multi-line macOS editor surface — click and type here.",
                    cx,
                )
            }),
            password_revealed: false,
            popup_open: false,
            popup_selected: 0,
            tokens: vec!["macOS".into(), "GPUI".into(), "SF Symbols".into()],
            selected_date: MacDate::new(2026, 12, 22),
            date_popover_open: false,
            selected_time: MacTime::new(9, 30),
            picked_file: None,
            picked_folder: None,
            show_popover: false,
            show_sheet: false,
            show_alert: false,
            show_palette: false,
            show_toast: true,
            disclosure_open: true,
            tree_expanded: true,
            selected_list_idx: 0,
            selected_table_row: Some(1),
            table_sort_asc: true,
            symbol_mode_idx: 0,
            symbol_weight_idx: 0,
            symbol_var_value: 0.75,
        }
    }

    pub fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }
}
