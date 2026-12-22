//! Platform bridge isolating macOS AppKit / CoreGraphics FFI.
//!
//! All `unsafe` Objective-C / CoreGraphics calls live inside this crate so that the theme,
//! symbol cache, core primitives, and widget crates remain pure safe Rust.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod fallback;

#[cfg(target_os = "macos")]
pub use macos::{rasterize_sf_symbol, system_accent_color, system_is_dark};
#[cfg(not(target_os = "macos"))]
pub use fallback::{rasterize_sf_symbol, system_accent_color, system_is_dark};

/// SF Symbol weight mirroring `NSFontWeight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlatformSymbolWeight {
    /// Ultra-light weight.
    UltraLight,
    /// Thin weight.
    Thin,
    /// Light weight.
    Light,
    /// Regular (default) weight.
    #[default]
    Regular,
    /// Medium weight.
    Medium,
    /// Semibold weight.
    Semibold,
    /// Bold weight.
    Bold,
    /// Heavy weight.
    Heavy,
    /// Black weight.
    Black,
}

/// SF Symbol scale mirroring `NSImageSymbolScale`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlatformSymbolScale {
    /// Small optical scale.
    Small,
    /// Medium (default) optical scale.
    #[default]
    Medium,
    /// Large optical scale.
    Large,
}

/// RGBA color in `0.0..=1.0` sRGB used when configuring native SF Symbol palettes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SymbolRgba {
    /// Red channel.
    pub r: f32,
    /// Green channel.
    pub g: f32,
    /// Blue channel.
    pub b: f32,
    /// Alpha channel.
    pub a: f32,
}

/// Rendering mode for native SF Symbols.
#[derive(Debug, Clone, PartialEq)]
pub enum PlatformRenderingMode {
    /// Single uniform tint color.
    Monochrome(SymbolRgba),
    /// Multi-opacity hierarchy derived from a single primary color.
    Hierarchical(SymbolRgba),
    /// Explicit per-layer palette colors.
    Palette(Vec<SymbolRgba>),
    /// Apple's intrinsic multicolor rendering.
    Multicolor,
}

/// Parameters describing how a native SF Symbol should be rasterized.
#[derive(Debug, Clone)]
pub struct SymbolRasterRequest<'a> {
    /// Apple SF Symbol name (e.g., `"magnifyingglass"`).
    pub name: &'a str,
    /// Logical point size.
    pub point_size: f32,
    /// Window backing scale factor (e.g., `2.0` on Retina displays).
    pub scale_factor: f32,
    /// Symbol font weight.
    pub weight: PlatformSymbolWeight,
    /// Optical scale relative to surrounding text.
    pub symbol_scale: PlatformSymbolScale,
    /// Color / layer rendering mode.
    pub rendering_mode: PlatformRenderingMode,
    /// Optional variable value in `0.0..=1.0` for dynamic symbols (Wi-Fi, volume, etc.).
    pub variable_value: Option<f32>,
    /// Optional accessibility label passed to AppKit.
    pub accessibility_description: Option<&'a str>,
}

/// Premultiplied BGRA bitmap returned from native symbol rasterization.
#[derive(Debug, Clone)]
pub struct RasterizedSymbol {
    /// Pixel width.
    pub width: u32,
    /// Pixel height.
    pub height: u32,
    /// Premultiplied BGRA bytes ready for GPUI `RenderImage`.
    pub bgra_pixels: Vec<u8>,
}
