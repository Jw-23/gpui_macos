//! Semantic color palettes and system accent colors matching macOS Light & Dark modes.

use gpui::{Hsla, hsla, rgba};

/// Standard macOS system accent colors exposed in System Settings → Appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AccentColor {
    /// Default macOS system blue.
    #[default]
    Blue,
    /// System purple.
    Purple,
    /// System pink.
    Pink,
    /// System red.
    Red,
    /// System orange.
    Orange,
    /// System yellow.
    Yellow,
    /// System green.
    Green,
    /// Neutral graphite accent.
    Graphite,
}

impl AccentColor {
    /// All standard accent color variants in System Settings order.
    pub const ALL: [AccentColor; 8] = [
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Graphite,
    ];

    /// Human-readable display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Red => "Red",
            Self::Orange => "Orange",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::Graphite => "Graphite",
        }
    }

    /// Primary accent color for the requested appearance.
    pub fn primary(self, is_dark: bool) -> Hsla {
        let hex = match (self, is_dark) {
            (Self::Blue, false) => 0x007A_FFFF,
            (Self::Blue, true) => 0x0A84_FFFF,
            (Self::Purple, false) => 0x953D_96FF,
            (Self::Purple, true) => 0xBF5A_F2FF,
            (Self::Pink, false) => 0xF74F_9EFF,
            (Self::Pink, true) => 0xFF37_5FFF,
            (Self::Red, false) => 0xE038_3EFF,
            (Self::Red, true) => 0xFF45_3AFF,
            (Self::Orange, false) => 0xF782_1BFF,
            (Self::Orange, true) => 0xFF9F_0AFF,
            (Self::Yellow, false) => 0xF7C9_16FF,
            (Self::Yellow, true) => 0xFFD6_0AFF,
            (Self::Green, false) => 0x34C7_59FF,
            (Self::Green, true) => 0x30D1_58FF,
            (Self::Graphite, false) => 0x8E8E_93FF,
            (Self::Graphite, true) => 0x9898_9DFF,
        };
        hsla_from_rgba(hex)
    }

    /// Slightly emphasized accent color used on hover.
    pub fn hover(self, is_dark: bool) -> Hsla {
        let base = self.primary(is_dark);
        if is_dark {
            hsla(base.h, base.s, (base.l + 0.06).min(1.0), base.a)
        } else {
            hsla(base.h, base.s, (base.l - 0.05).max(0.0), base.a)
        }
    }

    /// Pressed accent color.
    pub fn active(self, is_dark: bool) -> Hsla {
        let base = self.primary(is_dark);
        if is_dark {
            hsla(base.h, base.s, (base.l - 0.06).max(0.0), base.a)
        } else {
            hsla(base.h, base.s, (base.l - 0.11).max(0.0), base.a)
        }
    }

    /// Foreground color placed over the solid accent fill.
    pub fn on_accent(self, is_dark: bool) -> Hsla {
        match (self, is_dark) {
            (Self::Yellow, _) => rgba(0x1D1D_1FFF).into(),
            _ => rgba(0xFFFF_FFFF).into(),
        }
    }
}

/// Complete semantic color table for a macOS theme configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeColors {
    /// Main window chrome / canvas background.
    pub window_bg: Hsla,
    /// Primary content surface background.
    pub content_bg: Hsla,
    /// Translucent sidebar surface background.
    pub sidebar_bg: Hsla,
    /// Integrated titlebar / toolbar surface background.
    pub toolbar_bg: Hsla,
    /// Elevated popover / card / menu background.
    pub elevated_bg: Hsla,
    /// Grouped inset form section background (System Settings style).
    pub group_bg: Hsla,

    /// Primary label color (`labelColor`).
    pub label: Hsla,
    /// Secondary label color (`secondaryLabelColor`).
    pub secondary_label: Hsla,
    /// Tertiary label color (`tertiaryLabelColor`).
    pub tertiary_label: Hsla,
    /// Quaternary label color (`quaternaryLabelColor`).
    pub quaternary_label: Hsla,

    /// Standard divider / separator line (`separatorColor`).
    pub separator: Hsla,
    /// Subtle hairline border for cards and controls.
    pub hairline: Hsla,

    /// Default push button / control background.
    pub control_bg: Hsla,
    /// Hovered control background.
    pub control_hover: Hsla,
    /// Pressed control background.
    pub control_active: Hsla,
    /// Control border stroke.
    pub control_border: Hsla,
    /// Disabled control background.
    pub control_disabled_bg: Hsla,
    /// Unchecked track color for switches, sliders, and progress bars.
    pub track_bg: Hsla,

    /// System accent color.
    pub accent: Hsla,
    /// Hovered accent color.
    pub accent_hover: Hsla,
    /// Pressed accent color.
    pub accent_active: Hsla,
    /// Foreground text/icon color rendered on top of `accent`.
    pub accent_text: Hsla,
    /// Low-opacity tinted accent fill (e.g., active sidebar row or soft badge).
    pub accent_soft: Hsla,
    /// Keyboard focus ring color.
    pub focus_ring: Hsla,

    /// Semantic destructive / error color (`systemRed`).
    pub destructive: Hsla,
    /// Hovered destructive color.
    pub destructive_hover: Hsla,
    /// Semantic success color (`systemGreen`).
    pub success: Hsla,
    /// Semantic warning color (`systemOrange`).
    pub warning: Hsla,

    /// Active selection background (e.g., selected row in active window).
    pub selection_bg: Hsla,
    /// Inactive selection background (when window loses key focus).
    pub selection_inactive_bg: Hsla,
    /// Modal dimming backdrop scrim for `Sheet` and `AlertDialog`.
    pub backdrop: Hsla,
    /// Alternating subtle row background for `List` and `TableView`.
    pub row_alt_bg: Hsla,
    /// Elevated popup / menu / popover background.
    pub popup_bg: Hsla,
    /// Active tab fill background.
    pub tab_active_bg: Hsla,
    /// Shadow tint color.
    pub shadow: Hsla,
}

impl ThemeColors {
    /// Builds the Light appearance semantic palette.
    pub fn light(accent: AccentColor, tinted_glass: bool) -> Self {
        let accent_primary = accent.primary(false);
        let sidebar_alpha = if tinted_glass { 0.88 } else { 0.72 };
        let toolbar_alpha = if tinted_glass { 0.90 } else { 0.76 };
        let elevated_alpha = if tinted_glass { 0.96 } else { 0.86 };

        Self {
            window_bg: hsla_from_rgba(0xF5F5_F7FF),
            content_bg: hsla_from_rgba(0xFFFF_FFFF),
            sidebar_bg: hsla_with_alpha(0xECEC_F0FF, sidebar_alpha),
            toolbar_bg: hsla_with_alpha(0xF6F6_F8FF, toolbar_alpha),
            elevated_bg: hsla_with_alpha(0xFFFF_FFFF, elevated_alpha),
            group_bg: hsla_from_rgba(0xFFFF_FFFF),

            label: hsla_from_rgba(0x1D1D_1FFF),
            secondary_label: hsla_with_alpha(0x0000_00FF, 0.56),
            tertiary_label: hsla_with_alpha(0x0000_00FF, 0.32),
            quaternary_label: hsla_with_alpha(0x0000_00FF, 0.16),

            separator: hsla_with_alpha(0x0000_00FF, 0.10),
            hairline: hsla_with_alpha(0x0000_00FF, 0.08),

            control_bg: hsla_from_rgba(0xFFFF_FFFF),
            control_hover: hsla_from_rgba(0xF2F2_F5FF),
            control_active: hsla_from_rgba(0xE5E5_EAFF),
            control_border: hsla_with_alpha(0x0000_00FF, 0.14),
            control_disabled_bg: hsla_with_alpha(0x0000_00FF, 0.04),
            track_bg: hsla_with_alpha(0x0000_00FF, 0.10),

            accent: accent_primary,
            accent_hover: accent.hover(false),
            accent_active: accent.active(false),
            accent_text: accent.on_accent(false),
            accent_soft: hsla(accent_primary.h, accent_primary.s, accent_primary.l, 0.14),
            focus_ring: hsla(accent_primary.h, accent_primary.s, accent_primary.l, 0.45),

            destructive: hsla_from_rgba(0xFF3B_30FF),
            destructive_hover: hsla_from_rgba(0xE633_29FF),
            success: hsla_from_rgba(0x28CD_41FF),
            warning: hsla_from_rgba(0xFF95_00FF),

            selection_bg: accent_primary,
            selection_inactive_bg: hsla_with_alpha(0x0000_00FF, 0.09),
            backdrop: hsla_with_alpha(0x0000_00FF, 0.24),
            row_alt_bg: hsla_with_alpha(0x0000_00FF, 0.03),
            popup_bg: hsla_with_alpha(0xFFFF_FFFF, elevated_alpha),
            tab_active_bg: hsla_from_rgba(0xFFFF_FFFF),
            shadow: hsla_with_alpha(0x0000_00FF, 0.12),
        }
    }

    /// Builds the Dark appearance semantic palette.
    pub fn dark(accent: AccentColor, tinted_glass: bool) -> Self {
        let accent_primary = accent.primary(true);
        let sidebar_alpha = if tinted_glass { 0.90 } else { 0.74 };
        let toolbar_alpha = if tinted_glass { 0.92 } else { 0.78 };
        let elevated_alpha = if tinted_glass { 0.96 } else { 0.86 };

        Self {
            window_bg: hsla_from_rgba(0x1E1E_20FF),
            content_bg: hsla_from_rgba(0x2323_26FF),
            sidebar_bg: hsla_with_alpha(0x2525_28FF, sidebar_alpha),
            toolbar_bg: hsla_with_alpha(0x2C2C_2FFF, toolbar_alpha),
            elevated_bg: hsla_with_alpha(0x2E2E_32FF, elevated_alpha),
            group_bg: hsla_with_alpha(0xFFFF_FFFF, 0.055),

            label: hsla_with_alpha(0xFFFF_FFFF, 0.92),
            secondary_label: hsla_with_alpha(0xFFFF_FFFF, 0.58),
            tertiary_label: hsla_with_alpha(0xFFFF_FFFF, 0.34),
            quaternary_label: hsla_with_alpha(0xFFFF_FFFF, 0.16),

            separator: hsla_with_alpha(0xFFFF_FFFF, 0.10),
            hairline: hsla_with_alpha(0xFFFF_FFFF, 0.08),

            control_bg: hsla_with_alpha(0xFFFF_FFFF, 0.10),
            control_hover: hsla_with_alpha(0xFFFF_FFFF, 0.15),
            control_active: hsla_with_alpha(0xFFFF_FFFF, 0.20),
            control_border: hsla_with_alpha(0xFFFF_FFFF, 0.14),
            control_disabled_bg: hsla_with_alpha(0xFFFF_FFFF, 0.04),
            track_bg: hsla_with_alpha(0xFFFF_FFFF, 0.16),

            accent: accent_primary,
            accent_hover: accent.hover(true),
            accent_active: accent.active(true),
            accent_text: accent.on_accent(true),
            accent_soft: hsla(accent_primary.h, accent_primary.s, accent_primary.l, 0.22),
            focus_ring: hsla(accent_primary.h, accent_primary.s, accent_primary.l, 0.55),

            destructive: hsla_from_rgba(0xFF45_3AFF),
            destructive_hover: hsla_from_rgba(0xFF69_61FF),
            success: hsla_from_rgba(0x32D7_4BFF),
            warning: hsla_from_rgba(0xFF9F_0AFF),

            selection_bg: accent_primary,
            selection_inactive_bg: hsla_with_alpha(0xFFFF_FFFF, 0.12),
            backdrop: hsla_with_alpha(0x0000_00FF, 0.45),
            row_alt_bg: hsla_with_alpha(0xFFFF_FFFF, 0.03),
            popup_bg: hsla_with_alpha(0x2E2E_32FF, elevated_alpha),
            tab_active_bg: hsla_with_alpha(0xFFFF_FFFF, 0.14),
            shadow: hsla_with_alpha(0x0000_00FF, 0.42),
        }
    }
}

#[inline]
fn hsla_from_rgba(hex: u32) -> Hsla {
    rgba(hex).into()
}

#[inline]
fn hsla_with_alpha(hex: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = rgba(hex).into();
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_colors_are_opaque() {
        for accent in AccentColor::ALL {
            assert_eq!(accent.primary(false).a, 1.0);
            assert_eq!(accent.primary(true).a, 1.0);
        }
    }

    #[test]
    fn tinted_glass_is_more_opaque_than_clear() {
        let clear = ThemeColors::light(AccentColor::Blue, false);
        let tinted = ThemeColors::light(AccentColor::Blue, true);
        assert!(tinted.sidebar_bg.a > clear.sidebar_bg.a);
        assert!(tinted.toolbar_bg.a > clear.toolbar_bg.a);

        let dark_clear = ThemeColors::dark(AccentColor::Blue, false);
        let dark_tinted = ThemeColors::dark(AccentColor::Blue, true);
        assert!(dark_tinted.sidebar_bg.a > dark_clear.sidebar_bg.a);
        assert!(dark_tinted.toolbar_bg.a > dark_clear.toolbar_bg.a);
    }

    #[test]
    fn accent_hover_and_active_stay_in_unit_range() {
        for accent in AccentColor::ALL {
            assert!(!accent.label().is_empty());
            for is_dark in [false, true] {
                let hover = accent.hover(is_dark);
                let active = accent.active(is_dark);
                assert!((0.0..=1.0).contains(&hover.l));
                assert!((0.0..=1.0).contains(&active.l));
                assert_eq!(hover.a, 1.0);
                assert_eq!(active.a, 1.0);
            }
        }
    }

    #[test]
    fn on_accent_uses_dark_text_for_yellow() {
        let yellow_fg = AccentColor::Yellow.on_accent(false);
        let blue_fg = AccentColor::Blue.on_accent(false);
        assert!(yellow_fg.l < 0.25);
        assert!(blue_fg.l > 0.9);
    }
}
