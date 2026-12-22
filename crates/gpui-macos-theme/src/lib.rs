//! Semantic macOS design tokens, typography, radii, shadows, and `ControlSize` metrics.
//!
//! Downstream apps read tokens through [`ActiveTheme::theme`] (`cx.theme()`) so Light/Dark mode,
//! system accent colors, window presets (`Tahoe` vs `Sequoia`), and Liquid Glass modes update
//! every control instantaneously.

mod colors;
mod metrics;
mod theme;

pub use colors::{AccentColor, ThemeColors};
pub use metrics::{ControlMetrics, ControlSize, ThemeRadii, ThemeShadows, ThemeSpacing, ThemeTypography};
pub use theme::{ActiveTheme, AppearanceMode, GlassMode, MacTheme, ThemePreset};
