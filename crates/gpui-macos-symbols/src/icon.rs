//! Ergonomic [`Icon`] element rendering native SF Symbols at Retina scale.

use gpui::{
    App, ElementId, Hsla, ImageSource, IntoElement, ObjectFit, Pixels, RenderOnce, SharedString,
    Styled, StyledImage, Window, div, img, px,
};
use gpui_macos_platform::{
    PlatformRenderingMode, PlatformSymbolScale, PlatformSymbolWeight, SymbolRasterRequest,
    SymbolRgba,
};
use gpui_macos_theme::{ActiveTheme, ControlSize};

use crate::cache::{GLOBAL_SYMBOL_CACHE, SymbolCacheKey};
use crate::symbol::SfSymbol;

/// SF Symbol weight mirroring `NSFontWeight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SymbolWeight {
    /// Ultra-light weight.
    UltraLight,
    /// Thin weight.
    Thin,
    /// Light weight.
    Light,
    /// Regular weight (default).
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

impl SymbolWeight {
    const fn to_platform(self) -> PlatformSymbolWeight {
        match self {
            Self::UltraLight => PlatformSymbolWeight::UltraLight,
            Self::Thin => PlatformSymbolWeight::Thin,
            Self::Light => PlatformSymbolWeight::Light,
            Self::Regular => PlatformSymbolWeight::Regular,
            Self::Medium => PlatformSymbolWeight::Medium,
            Self::Semibold => PlatformSymbolWeight::Semibold,
            Self::Bold => PlatformSymbolWeight::Bold,
            Self::Heavy => PlatformSymbolWeight::Heavy,
            Self::Black => PlatformSymbolWeight::Black,
        }
    }

    const fn discriminant(self) -> u8 {
        match self {
            Self::UltraLight => 0,
            Self::Thin => 1,
            Self::Light => 2,
            Self::Regular => 3,
            Self::Medium => 4,
            Self::Semibold => 5,
            Self::Bold => 6,
            Self::Heavy => 7,
            Self::Black => 8,
        }
    }
}

/// SF Symbol optical scale relative to surrounding text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SymbolScale {
    /// Small optical scale.
    Small,
    /// Medium optical scale (default).
    #[default]
    Medium,
    /// Large optical scale.
    Large,
}

impl SymbolScale {
    const fn to_platform(self) -> PlatformSymbolScale {
        match self {
            Self::Small => PlatformSymbolScale::Small,
            Self::Medium => PlatformSymbolScale::Medium,
            Self::Large => PlatformSymbolScale::Large,
        }
    }

    const fn discriminant(self) -> u8 {
        match self {
            Self::Small => 0,
            Self::Medium => 1,
            Self::Large => 2,
        }
    }
}

/// Rendering mode for native SF Symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SymbolRenderingMode {
    /// Single uniform tint color (default).
    #[default]
    Monochrome,
    /// Opacity hierarchy derived from the primary color.
    Hierarchical,
    /// Explicit per-layer palette colors (configure via [`Icon::palette`]).
    Palette,
    /// Apple's intrinsic multicolor rendering.
    Multicolor,
}

/// Ergonomic GPUI element that renders a genuine native macOS SF Symbol.
///
/// # Example
/// ```ignore
/// Icon::new(SfSymbol::Wifi)
///     .weight(SymbolWeight::Semibold)
///     .rendering_mode(SymbolRenderingMode::Hierarchical)
///     .variable_value(0.75)
///     .point_size(px(18.0))
///     .color(cx.theme().colors.accent)
/// ```
#[derive(IntoElement)]
pub struct Icon {
    symbol: SfSymbol,
    point_size: Pixels,
    weight: SymbolWeight,
    scale: SymbolScale,
    rendering_mode: SymbolRenderingMode,
    color: Option<Hsla>,
    palette: Vec<Hsla>,
    variable_value: Option<f32>,
    accessibility_description: Option<SharedString>,
    id: Option<ElementId>,
}

impl Icon {
    /// Creates a new SF Symbol icon with standard 14pt regular monochrome defaults.
    pub fn new(symbol: impl Into<SfSymbol>) -> Self {
        Self {
            symbol: symbol.into(),
            point_size: px(14.0),
            weight: SymbolWeight::Regular,
            scale: SymbolScale::Medium,
            rendering_mode: SymbolRenderingMode::Monochrome,
            color: None,
            palette: Vec::new(),
            variable_value: None,
            accessibility_description: None,
            id: None,
        }
    }

    /// Sets the logical point size of the symbol.
    pub fn point_size(mut self, size: impl Into<Pixels>) -> Self {
        self.point_size = size.into();
        self
    }

    /// Sizes the icon to match a [`ControlSize`].
    pub fn control_size(mut self, size: ControlSize) -> Self {
        self.point_size = match size {
            ControlSize::Mini => px(11.0),
            ControlSize::Small => px(12.5),
            ControlSize::Regular => px(14.0),
            ControlSize::Large => px(16.0),
        };
        self
    }

    /// Extra-small icon (11pt).
    pub fn mini(self) -> Self {
        self.control_size(ControlSize::Mini)
    }

    /// Small icon (12.5pt).
    pub fn sm(self) -> Self {
        self.control_size(ControlSize::Small)
    }

    /// Regular icon (14pt).
    pub fn regular(self) -> Self {
        self.control_size(ControlSize::Regular)
    }

    /// Large icon (16pt).
    pub fn lg(self) -> Self {
        self.control_size(ControlSize::Large)
    }

    /// Sets the SF Symbol font weight.
    pub fn weight(mut self, weight: SymbolWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Sets the SF Symbol optical scale.
    pub fn symbol_scale(mut self, scale: SymbolScale) -> Self {
        self.scale = scale;
        self
    }

    /// Sets the SF Symbol rendering mode.
    pub fn rendering_mode(mut self, mode: SymbolRenderingMode) -> Self {
        self.rendering_mode = mode;
        self
    }

    /// Sets the primary tint color (used by `Monochrome` and `Hierarchical` modes).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Configures explicit palette colors and switches rendering mode to [`SymbolRenderingMode::Palette`].
    pub fn palette(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.palette = colors.into_iter().collect();
        self.rendering_mode = SymbolRenderingMode::Palette;
        self
    }

    /// Sets the variable value (`0.0..=1.0`) for dynamic SF Symbols such as `wifi` or `speaker.wave.3`.
    pub fn variable_value(mut self, value: f32) -> Self {
        self.variable_value = Some(value.clamp(0.0, 1.0));
        self
    }

    /// Attaches an accessibility description passed to AppKit.
    pub fn accessibility_description(mut self, desc: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(desc.into());
        self
    }

    /// Sets an explicit GPUI element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let primary = self.color.unwrap_or_else(|| cx.theme().colors.label);
        let point_size_f32: f32 = self.point_size.into();
        let scale_factor = window.scale_factor();

        let (mode_disc, platform_mode, encoded_colors) = match self.rendering_mode {
            SymbolRenderingMode::Monochrome => {
                let rgba = hsla_to_rgba(primary);
                (
                    0u8,
                    PlatformRenderingMode::Monochrome(rgba),
                    vec![encode_rgba(rgba)],
                )
            }
            SymbolRenderingMode::Hierarchical => {
                let rgba = hsla_to_rgba(primary);
                (
                    1u8,
                    PlatformRenderingMode::Hierarchical(rgba),
                    vec![encode_rgba(rgba)],
                )
            }
            SymbolRenderingMode::Palette => {
                let rgbas: Vec<SymbolRgba> = self.palette.iter().copied().map(hsla_to_rgba).collect();
                let encoded = rgbas.iter().copied().map(encode_rgba).collect();
                (2u8, PlatformRenderingMode::Palette(rgbas), encoded)
            }
            SymbolRenderingMode::Multicolor => (3u8, PlatformRenderingMode::Multicolor, Vec::new()),
        };

        let key = SymbolCacheKey {
            name: self.symbol.name().to_owned(),
            point_size_bits: point_size_f32.to_bits(),
            scale_factor_bits: scale_factor.to_bits(),
            weight: self.weight.discriminant(),
            symbol_scale: self.scale.discriminant(),
            mode: mode_disc,
            colors: encoded_colors,
            variable_value_bits: self.variable_value.map(f32::to_bits),
        };

        let req = SymbolRasterRequest {
            name: self.symbol.name(),
            point_size: point_size_f32,
            scale_factor,
            weight: self.weight.to_platform(),
            symbol_scale: self.scale.to_platform(),
            rendering_mode: platform_mode,
            variable_value: self.variable_value,
            accessibility_description: self.accessibility_description.as_ref().map(|s| s.as_ref()),
        };

        let container_size = px(point_size_f32 + 4.0);

        if let Some(render_image) = GLOBAL_SYMBOL_CACHE.get_or_render(key, &req) {
            img(ImageSource::Render(render_image))
                .size(container_size)
                .object_fit(ObjectFit::Contain)
                .flex_shrink_0()
        } else {
            // Non-macOS or missing symbol fallback: render crisp SVG mapped from SfSymbol.
            let _ = self.id;
            let [r, g, b, _] = encode_rgba(hsla_to_rgba(primary));
            let hex = format!("#{r:02x}{g:02x}{b:02x}");
            let svg = crate::fallback_svg::fallback_svg(&self.symbol).replace("currentColor", &hex);
            let encoded = svg.replace('#', "%23").replace('"', "'");
            let uri = format!("data:image/svg+xml;utf8,{encoded}");
            img(ImageSource::from(gpui::SharedUri::from(uri)))
                .size(container_size)
                .object_fit(ObjectFit::Contain)
                .flex_shrink_0()
        }
    }
}

/// Converts a GPUI [`Hsla`] color into sRGB [`SymbolRgba`].
#[inline]
fn hsla_to_rgba(color: Hsla) -> SymbolRgba {
    let rgba = color.to_rgb();
    SymbolRgba {
        r: rgba.r,
        g: rgba.g,
        b: rgba.b,
        a: rgba.a,
    }
}

#[inline]
fn encode_rgba(c: SymbolRgba) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

/// Helper to create an empty placeholder box when a symbol is unavailable.
#[allow(dead_code)]
fn _unused_div() -> gpui::Div {
    div()
}
