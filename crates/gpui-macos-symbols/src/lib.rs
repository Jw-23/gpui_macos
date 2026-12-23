//! Native runtime SF Symbols library for `gpui-macos`.
//!
//! Renders genuine Apple SF Symbols at runtime via macOS AppKit into Retina-scaled, cached
//! GPUI [`RenderImage`]s — zero bundled copyrighted glyphs, 100% native optical sizing, weights,
//! rendering modes (`Monochrome`, `Hierarchical`, `Palette`, `Multicolor`), and `variable_value`.

mod cache;
mod fallback_svg;
mod icon;
mod symbol;

pub use cache::{SymbolCache, clear_symbol_cache};
pub use fallback_svg::{fallback_svg, fallback_svg_body};
pub use icon::{Icon, SymbolRenderingMode, SymbolScale, SymbolWeight};
pub use symbol::SfSymbol;
