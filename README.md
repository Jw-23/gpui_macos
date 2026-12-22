# gpui-macos

A foundational macOS-native GUI component library built on **GPUI 0.3** and genuine runtime **SF Symbols** (rendered via AppKit `NSImage` at Retina scale with zero bundled Apple glyphs).

## Features

- **Theme System (`gpui-macos-theme`)**: Semantic Light/Dark palettes, `Tahoe` (Liquid Glass) & `Sequoia` (Classic) presets, `Clear` / `Tinted` glass modes, 8 macOS system accent colors, and `ControlSize` metrics.
- **Native SF Symbols (`gpui-macos-symbols`)**: Type-safe `SfSymbol` enum + `SfSymbol::custom(...)`, Retina `RenderImage` cache, weights, optical scales, `Monochrome` / `Hierarchical` / `Palette` / `Multicolor`, and `variable_value`.
- **Ergonomic API (`gpui-macos-core`)**: Single `use gpui_macos::prelude::*;` import, fluent builders, uniform modifier traits (`Sizable`, `Disableable`, `Iconable`, `Tooltipable`), `hstack`/`vstack`/`spacer`, `MacDate`/`MacTime`, and `Backdrop`.
- **35+ Widgets (`gpui-macos-widgets`)**:
  - **Tabs**: `TabView` (`Settings`, `Document`, `Underline`, `Segmented`)
  - **Navigation & Layout**: `Sidebar` (collapsible sections + rail mode), `SplitView`, `InspectorPanel`, `KeyValueRow`, `Breadcrumb`, `DisclosureGroup`, `Titlebar`, `Card`, `StatusBar`, `EmptyState`
  - **Inputs & Pickers**: `TextField`, `PasswordField`, `SearchField`, `TextArea` (backed by interactive `TextInputState`), `Stepper`, `PopUpButton`, `ComboBox`, `TokenField`, `DatePicker` (`Compact` & `Graphical`), `TimePicker`, `ColorPicker`, `FilePicker` (native `NSOpenPanel` / `NSSavePanel`)
  - **Popups & Feedback**: `Popover`, `open_popup_window`, `Sheet`, `AlertDialog`, `Menu`, `CommandPalette`, `Tooltip`, `Toast`, `Banner`, `Spinner`
  - **Data & Metadata**: `List`, `TreeView`, `TableView`, `Badge`, `Divider`, `Avatar`, `KeyCap`

## Run the Gallery

```bash
cargo run -p gallery
```

## License

Dual-licensed under `Apache-2.0 OR MIT`.
