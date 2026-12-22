//! Uniform modifier traits implemented across `gpui-macos` widgets.

use gpui::SharedString;
use gpui_macos_symbols::SfSymbol;
use gpui_macos_theme::ControlSize;

/// Controls supporting the standard macOS [`ControlSize`] scale.
pub trait Sizable: Sized {
    /// Sets an explicit [`ControlSize`].
    fn with_size(self, size: ControlSize) -> Self;

    /// Uses [`ControlSize::Mini`].
    fn mini(self) -> Self {
        self.with_size(ControlSize::Mini)
    }

    /// Uses [`ControlSize::Small`].
    fn sm(self) -> Self {
        self.with_size(ControlSize::Small)
    }

    /// Uses [`ControlSize::Regular`].
    fn regular(self) -> Self {
        self.with_size(ControlSize::Regular)
    }

    /// Uses [`ControlSize::Large`].
    fn lg(self) -> Self {
        self.with_size(ControlSize::Large)
    }
}

/// Controls that can be disabled.
pub trait Disableable: Sized {
    /// Disables user interaction and applies macOS disabled visuals when `true`.
    fn disabled(self, disabled: bool) -> Self;
}

/// Controls that expose a selected/active visual state.
pub trait Selectable: Sized {
    /// Marks the control as selected when `true`.
    fn selected(self, selected: bool) -> Self;
}

/// Controls that accept a leading or trailing SF Symbol icon.
pub trait Iconable: Sized {
    /// Attaches a leading SF Symbol icon.
    fn icon(self, symbol: impl Into<SfSymbol>) -> Self;

    /// Attaches a trailing SF Symbol icon.
    fn trailing_icon(self, symbol: impl Into<SfSymbol>) -> Self {
        self.icon(symbol)
    }
}

/// Controls that accept a hover tooltip string.
pub trait Tooltipable: Sized {
    /// Sets the tooltip displayed on hover.
    fn tooltip(self, text: impl Into<SharedString>) -> Self;
}
