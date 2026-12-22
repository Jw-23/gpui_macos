//! Geometry, typography, spacing, radius, and shadow tokens for macOS controls.

use gpui::{BoxShadow, Pixels, SharedString, hsla, point, px};

use crate::theme::ThemePreset;

/// Standard macOS `NSControl.ControlSize` scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ControlSize {
    /// Extra-compact controls for inspectors and dense tables.
    Mini,
    /// Compact controls for toolbars and secondary panels.
    Small,
    /// Standard default macOS control size.
    #[default]
    Regular,
    /// Prominent controls for onboarding, empty states, and primary actions.
    Large,
}

impl ControlSize {
    /// All standard control sizes ordered from smallest to largest.
    pub const ALL: [ControlSize; 4] = [Self::Mini, Self::Small, Self::Regular, Self::Large];

    /// Human-readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mini => "Mini",
            Self::Small => "Small",
            Self::Regular => "Regular",
            Self::Large => "Large",
        }
    }

    /// Returns concrete geometry metrics for this size and theme preset.
    pub const fn metrics(self, preset: ThemePreset) -> ControlMetrics {
        let is_tahoe = matches!(preset, ThemePreset::Tahoe);
        match self {
            Self::Mini => ControlMetrics {
                height: px(18.0),
                padding_x: px(7.0),
                font_size: px(10.0),
                icon_size: px(11.0),
                radius: px(if is_tahoe { 9.0 } else { 4.0 }),
                gap: px(3.0),
            },
            Self::Small => ControlMetrics {
                height: px(22.0),
                padding_x: px(10.0),
                font_size: px(11.5),
                icon_size: px(12.5),
                radius: px(if is_tahoe { 11.0 } else { 5.0 }),
                gap: px(4.0),
            },
            Self::Regular => ControlMetrics {
                height: px(26.0),
                padding_x: px(12.0),
                font_size: px(13.0),
                icon_size: px(14.0),
                radius: px(if is_tahoe { 13.0 } else { 6.0 }),
                gap: px(5.0),
            },
            Self::Large => ControlMetrics {
                height: px(32.0),
                padding_x: px(16.0),
                font_size: px(14.0),
                icon_size: px(16.0),
                radius: px(if is_tahoe { 16.0 } else { 8.0 }),
                gap: px(6.0),
            },
        }
    }
}

/// Concrete pixel metrics derived from a [`ControlSize`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlMetrics {
    /// Control height in logical points.
    pub height: Pixels,
    /// Horizontal inner padding.
    pub padding_x: Pixels,
    /// Label font size.
    pub font_size: Pixels,
    /// Embedded SF Symbol point size.
    pub icon_size: Pixels,
    /// Corner radius.
    pub radius: Pixels,
    /// Spacing between icon and text label.
    pub gap: Pixels,
}

/// Spacing scale following Apple's 4pt grid with 2pt/6pt micro steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeSpacing {
    /// 2px hairline gap.
    pub xxs: Pixels,
    /// 4px tight gap.
    pub xs: Pixels,
    /// 6px compact gap.
    pub sm: Pixels,
    /// 8px default inline gap.
    pub md: Pixels,
    /// 12px section item gap.
    pub lg: Pixels,
    /// 16px panel padding.
    pub xl: Pixels,
    /// 20px window inset padding.
    pub xxl: Pixels,
    /// 24px major section break.
    pub xxxl: Pixels,
}

impl Default for ThemeSpacing {
    fn default() -> Self {
        Self {
            xxs: px(2.0),
            xs: px(4.0),
            sm: px(6.0),
            md: px(8.0),
            lg: px(12.0),
            xl: px(16.0),
            xxl: px(20.0),
            xxxl: px(24.0),
        }
    }
}

/// Corner radii matched to macOS Tahoe (Liquid Glass) or Sequoia (classic).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeRadii {
    /// Standard button/input radius.
    pub control: Pixels,
    /// Card / grouped form container radius.
    pub card: Pixels,
    /// Floating popover / menu radius.
    pub popover: Pixels,
    /// Sheet / dialog radius.
    pub sheet: Pixels,
    /// Window corner radius.
    pub window: Pixels,
    /// Full pill / capsule radius.
    pub pill: Pixels,
}

impl ThemeRadii {
    /// Returns corner radii for the given [`ThemePreset`].
    pub const fn for_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::Tahoe => Self {
                control: px(10.0),
                card: px(14.0),
                popover: px(14.0),
                sheet: px(18.0),
                window: px(16.0),
                pill: px(999.0),
            },
            ThemePreset::Sequoia => Self {
                control: px(6.0),
                card: px(10.0),
                popover: px(8.0),
                sheet: px(12.0),
                window: px(10.0),
                pill: px(999.0),
            },
        }
    }
}

/// Typography tokens aligned with Apple's SF Pro and SF Mono hierarchy.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTypography {
    /// Primary UI font family name.
    pub font_family: SharedString,
    /// Monospace font family name.
    pub mono_family: SharedString,
    /// Large title (26pt).
    pub large_title: Pixels,
    /// Title 1 (22pt).
    pub title1: Pixels,
    /// Title 2 (17pt).
    pub title2: Pixels,
    /// Title 3 (15pt).
    pub title3: Pixels,
    /// Headline / body bold (13pt).
    pub headline: Pixels,
    /// Default body (13pt).
    pub body: Pixels,
    /// Callout (12pt).
    pub callout: Pixels,
    /// Subheadline (11.5pt).
    pub subheadline: Pixels,
    /// Footnote (11pt).
    pub footnote: Pixels,
    /// Caption 1 (10pt).
    pub caption1: Pixels,
}

impl Default for ThemeTypography {
    fn default() -> Self {
        Self {
            font_family: ".SystemUIFont".into(),
            mono_family: "SF Mono".into(),
            large_title: px(26.0),
            title1: px(22.0),
            title2: px(17.0),
            title3: px(15.0),
            headline: px(13.0),
            body: px(13.0),
            callout: px(12.0),
            subheadline: px(11.5),
            footnote: px(11.0),
            caption1: px(10.0),
        }
    }
}

/// Layered macOS elevation shadows.
#[derive(Debug, Clone)]
pub struct ThemeShadows {
    /// Subtle control shadow (push buttons, switch thumbs).
    pub control: Vec<BoxShadow>,
    /// Card / grouped section shadow.
    pub card: Vec<BoxShadow>,
    /// Floating popover / menu shadow.
    pub popover: Vec<BoxShadow>,
}

impl ThemeShadows {
    /// Builds shadow definitions for Light or Dark mode.
    pub fn for_appearance(is_dark: bool) -> Self {
        if is_dark {
            Self {
                control: vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.35),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(2.0),
                    spread_radius: px(0.0),
                    inset: false,
                }],
                card: vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.28),
                    offset: point(px(0.0), px(2.0)),
                    blur_radius: px(8.0),
                    spread_radius: px(0.0),
                    inset: false,
                }],
                popover: vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.50),
                    offset: point(px(0.0), px(8.0)),
                    blur_radius: px(24.0),
                    spread_radius: px(0.0),
                    inset: false,
                }],
            }
        } else {
            Self {
                control: vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.08),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(2.0),
                    spread_radius: px(0.0),
                    inset: false,
                }],
                card: vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.05),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(4.0),
                    spread_radius: px(0.0),
                    inset: false,
                }],
                popover: vec![
                    BoxShadow {
                        color: hsla(0.0, 0.0, 0.0, 0.14),
                        offset: point(px(0.0), px(10.0)),
                        blur_radius: px(28.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    BoxShadow {
                        color: hsla(0.0, 0.0, 0.0, 0.06),
                        offset: point(px(0.0), px(2.0)),
                        blur_radius: px(6.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_sizes_scale_monotonically() {
        for preset in [ThemePreset::Tahoe, ThemePreset::Sequoia] {
            let mini = ControlSize::Mini.metrics(preset);
            let small = ControlSize::Small.metrics(preset);
            let regular = ControlSize::Regular.metrics(preset);
            let large = ControlSize::Large.metrics(preset);
            assert!(mini.height < small.height);
            assert!(small.height < regular.height);
            assert!(regular.height < large.height);
        }
    }
}
