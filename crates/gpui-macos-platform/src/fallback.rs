//! Graceful non-macOS fallbacks so workspace crates remain type-checkable across platforms.

use gpui_macos_theme::AccentColor;

use crate::{RasterizedSymbol, SymbolRasterRequest};

/// Returns `false` on non-macOS targets.
pub fn system_is_dark() -> bool {
    false
}

/// Returns [`AccentColor::Blue`] on non-macOS targets.
pub fn system_accent_color() -> AccentColor {
    AccentColor::Blue
}

/// Returns `None` on non-macOS targets where system SF Symbols are unavailable.
pub fn rasterize_sf_symbol(_req: &SymbolRasterRequest<'_>) -> Option<RasterizedSymbol> {
    None
}
