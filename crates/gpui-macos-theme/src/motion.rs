//! Motion durations and physical spring configurations for `gpui-macos`.

use std::time::Duration;

use gpui::SpringConfig;

/// Centralized motion tokens matching crisp, restrained macOS physics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeMotion {
    /// Micro-feedback duration (hover/focus cues, small reveals).
    pub duration_fast: Duration,
    /// Standard control transition duration (toggles, tabs, disclosure groups).
    pub duration_normal: Duration,
    /// Page / modal enter transition duration.
    pub duration_page: Duration,
    /// Overlay / toast exit transition duration (snappier than enter).
    pub duration_exit: Duration,
    /// One full revolution of the circular activity `Spinner`.
    pub spinner_period: Duration,
    /// One breathing cycle of the `Skeleton` loading shimmer.
    pub skeleton_period: Duration,
    /// Crisp spring for switches, segmented indicators, and chevrons.
    pub spring_snappy: SpringConfig,
    /// Smooth spring for sidebar width and determinate progress fills.
    pub spring_gentle: SpringConfig,
}

impl Default for ThemeMotion {
    fn default() -> Self {
        Self {
            duration_fast: Duration::from_millis(120),
            duration_normal: Duration::from_millis(180),
            duration_page: Duration::from_millis(220),
            duration_exit: Duration::from_millis(160),
            spinner_period: Duration::from_millis(850),
            skeleton_period: Duration::from_millis(1400),
            // Slightly underdamped-to-critical macOS-like response (zeta ~ 0.78).
            spring_snappy: SpringConfig::new(420.0, 32.0, 1.0),
            // Smooth, non-bouncy settling for larger layout transitions (zeta ~ 0.87).
            spring_gentle: SpringConfig::new(260.0, 28.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::SpringState;

    use super::*;

    #[test]
    fn durations_are_ordered_and_positive() {
        let m = ThemeMotion::default();
        assert!(m.duration_fast > Duration::ZERO);
        assert!(m.duration_fast < m.duration_normal);
        assert!(m.duration_normal < m.duration_page);
        assert!(m.duration_exit > Duration::ZERO);
        assert!(m.duration_exit <= m.duration_page);
        assert!(m.spinner_period > Duration::ZERO);
        assert!(m.skeleton_period > m.spinner_period);
    }

    #[test]
    fn spring_configs_are_stable_and_settle() {
        let m = ThemeMotion::default();
        let initial = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        for cfg in [m.spring_snappy, m.spring_gentle] {
            let (omega, zeta) = cfg.canonical();
            assert!(omega > 0.0 && omega.is_finite());
            assert!(zeta > 0.5 && zeta < 1.5, "unexpected damping ratio {zeta}");
            let settle = cfg.settle_time(initial, 1.0, 0.001);
            assert!(settle > Duration::ZERO);
            assert!(settle < Duration::from_secs(1), "slow settle: {settle:?}");
        }
    }
}
