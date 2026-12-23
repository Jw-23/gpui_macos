//! Foundational macOS-native GUI library built on GPUI 0.3 and genuine system SF Symbols.
//!
//! # Quick Start
//! ```ignore
//! use gpui_macos::prelude::*;
//!
//! gpui_macos::init(cx);
//!
//! let ui = vstack()
//!     .gap_3()
//!     .child(Button::primary("Save").icon(SfSymbol::Checkmark).shortcut("⌘S"));
//! ```

pub use gpui_macos_core as core;
pub use gpui_macos_platform as platform;
pub use gpui_macos_symbols as symbols;
pub use gpui_macos_theme as theme;
pub use gpui_macos_widgets as widgets;

use gpui::{App, TitlebarOptions, point, px};

/// Initializes `gpui-macos` by detecting the host macOS appearance and accent color
/// and registering the global [`theme::MacTheme`].
pub fn init(cx: &mut App) {
    let is_dark = platform::system_is_dark();
    let accent = platform::system_accent_color();
    theme::MacTheme::init(cx, is_dark, accent);
}

/// Returns recommended [`TitlebarOptions`] for a unified macOS window with native traffic lights.
pub fn macos_titlebar_options() -> TitlebarOptions {
    TitlebarOptions {
        appears_transparent: true,
        traffic_light_position: Some(point(px(14.0), px(14.0))),
        ..Default::default()
    }
}

/// Ergonomic single-import prelude for downstream GUI apps.
pub mod prelude {
    pub use gpui::{
        AppContext, InteractiveElement, IntoElement, ParentElement, Render, RenderOnce,
        StatefulInteractiveElement, Styled, TaskExt,
    };
    pub use gpui_macos_core::{
        AnimatedPresence, Backdrop, CallbackExt, Disableable, Iconable, MacDate, MacTime,
        PageTransition, PresencePhase, PresenceTracker, Selectable, Sizable, Tooltipable,
        TransitionKind, focus_ring, hstack, lerp_clamped, lerp_f32, lerp_hsla, spacer,
        transition_metrics, vstack,
    };
    pub use gpui_macos_symbols::{
        Icon, SfSymbol, SymbolRenderingMode, SymbolScale, SymbolWeight,
    };
    pub use gpui_macos_theme::{
        AccentColor, ActiveTheme, AppearanceMode, ControlMetrics, ControlSize, GlassMode, MacTheme,
        ThemeColors, ThemeMotion, ThemePreset,
    };
    pub use gpui_macos_widgets::{
        AlertDialog, Avatar, Badge, BadgeVariant, Banner, Breadcrumb, BreadcrumbItem, Button,
        ButtonShape, ButtonVariant, Card, Checkbox, CheckboxState, ColorPicker, ComboBox,
        CommandItem,
        CommandPalette, ContextMenu, DatePicker, DatePickerMode, DisclosureGroup, Divider,
        EmptyState, ErrorState, FilePicker, FormRow, FormSection, InspectorPanel, KeyCap,
        KeyValueRow, List, ListItem, Menu, MenuEntry, MenuItem, MenuSeparator, PasswordField,
        PopUpButton, Popover, PopupWindowOptions, ProgressBar, RadioButton, SearchField,
        SegmentedControl, Sheet, Sidebar, SidebarItem, SidebarSection, Skeleton, Slider,
        SortDirection, Spinner, SplitAxis, SplitView, StatusBar, Stepper, TabItem, TabStyle,
        TabView, TableColumn, TableView, TextArea, TextField, TextInputState, TimePicker, Titlebar,
        Toast, ToastMessage, ToastQueue, ToastVariant, Toggle, TokenField, Tooltip, TreeNode,
        TreeView, open_popup_window, prompt_open_file, prompt_open_folder, prompt_save_file,
    };
}
