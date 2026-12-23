//! Global [`MacTheme`] state and ergonomic `cx.theme()` access trait.

use gpui::{App, BorrowAppContext, Global};

use crate::colors::{AccentColor, ThemeColors};
use crate::metrics::{ControlMetrics, ControlSize, ThemeRadii, ThemeShadows, ThemeSpacing, ThemeTypography};
use crate::motion::ThemeMotion;

/// Visual era preset for macOS chrome and control geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemePreset {
    /// Modern macOS 26 (Tahoe) Liquid Glass aesthetic with rounder pill controls.
    #[default]
    Tahoe,
    /// Classic macOS 14/15 (Sonoma/Sequoia) crisp AppKit aesthetic.
    Sequoia,
}

impl ThemePreset {
    /// Human-readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Tahoe => "Tahoe (Liquid Glass)",
            Self::Sequoia => "Sequoia (Classic)",
        }
    }
}

/// Appearance polarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppearanceMode {
    /// Light mode.
    Light,
    /// Dark mode.
    Dark,
    /// Follow the host operating system appearance.
    #[default]
    System,
}

/// Liquid Glass translucency density.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlassMode {
    /// More translucent, lets more background color bleed through.
    Clear,
    /// Higher opacity for stronger text legibility.
    #[default]
    Tinted,
}

/// Global macOS theme stored in GPUI's application context.
#[derive(Debug, Clone)]
pub struct MacTheme {
    /// Active visual era preset.
    pub preset: ThemePreset,
    /// Whether the resolved appearance is currently dark.
    pub is_dark: bool,
    /// Requested appearance mode.
    pub appearance: AppearanceMode,
    /// Active system accent color.
    pub accent: AccentColor,
    /// Liquid Glass translucency mode.
    pub glass_mode: GlassMode,
    /// Resolved semantic colors.
    pub colors: ThemeColors,
    /// Spacing scale.
    pub spacing: ThemeSpacing,
    /// Corner radii.
    pub radii: ThemeRadii,
    /// Typography scale.
    pub typography: ThemeTypography,
    /// Elevation shadows.
    pub shadows: ThemeShadows,
    /// Motion durations and spring parameters.
    pub motion: ThemeMotion,
}

impl Global for MacTheme {}

impl Default for MacTheme {
    fn default() -> Self {
        Self::new(ThemePreset::Tahoe, false, AccentColor::Blue, GlassMode::Tinted)
    }
}

impl MacTheme {
    /// Constructs a resolved theme from the requested options.
    pub fn new(
        preset: ThemePreset,
        is_dark: bool,
        accent: AccentColor,
        glass_mode: GlassMode,
    ) -> Self {
        let tinted = matches!(glass_mode, GlassMode::Tinted);
        let colors = if is_dark {
            ThemeColors::dark(accent, tinted)
        } else {
            ThemeColors::light(accent, tinted)
        };

        Self {
            preset,
            is_dark,
            appearance: if is_dark {
                AppearanceMode::Dark
            } else {
                AppearanceMode::Light
            },
            accent,
            glass_mode,
            colors,
            spacing: ThemeSpacing::default(),
            radii: ThemeRadii::for_preset(preset),
            typography: ThemeTypography::default(),
            shadows: ThemeShadows::for_appearance(is_dark),
            motion: ThemeMotion::default(),
        }
    }

    /// Recomputes derived palettes and radii after changing any knob.
    pub fn rebuild(&mut self) {
        let tinted = matches!(self.glass_mode, GlassMode::Tinted);
        self.colors = if self.is_dark {
            ThemeColors::dark(self.accent, tinted)
        } else {
            ThemeColors::light(self.accent, tinted)
        };
        self.radii = ThemeRadii::for_preset(self.preset);
        self.shadows = ThemeShadows::for_appearance(self.is_dark);
    }

    /// Updates the theme preset and refreshes derived tokens.
    pub fn set_preset(&mut self, preset: ThemePreset) {
        self.preset = preset;
        self.rebuild();
    }

    /// Updates Light/Dark polarity and refreshes derived tokens.
    pub fn set_dark(&mut self, is_dark: bool) {
        self.is_dark = is_dark;
        self.appearance = if is_dark {
            AppearanceMode::Dark
        } else {
            AppearanceMode::Light
        };
        self.rebuild();
    }

    /// Updates the accent color and refreshes derived tokens.
    pub fn set_accent(&mut self, accent: AccentColor) {
        self.accent = accent;
        self.rebuild();
    }

    /// Updates the Liquid Glass mode and refreshes derived tokens.
    pub fn set_glass_mode(&mut self, mode: GlassMode) {
        self.glass_mode = mode;
        self.rebuild();
    }

    /// Returns concrete geometry metrics for the requested [`ControlSize`].
    pub const fn control_metrics(&self, size: ControlSize) -> ControlMetrics {
        size.metrics(self.preset)
    }

    /// Installs the default theme into the GPUI [`App`] context if not already present.
    pub fn init(cx: &mut App, system_is_dark: bool, system_accent: AccentColor) {
        let mut theme = Self::new(
            ThemePreset::Tahoe,
            system_is_dark,
            system_accent,
            GlassMode::Tinted,
        );
        theme.appearance = AppearanceMode::System;
        cx.set_global(theme);
    }

    /// Mutates the global theme and notifies all windows to re-render.
    pub fn update_global(cx: &mut App, f: impl FnOnce(&mut Self)) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        cx.update_global::<Self, _>(|theme, cx| {
            f(theme);
            cx.refresh_windows();
        });
    }
}

/// Extension trait providing ergonomic `cx.theme()` access inside GPUI render and update callbacks.
pub trait ActiveTheme {
    /// Returns the active [`MacTheme`].
    fn theme(&self) -> &MacTheme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &MacTheme {
        self.global::<MacTheme>()
    }
}
