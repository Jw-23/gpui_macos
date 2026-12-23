//! Pure Rust motion math, enter/exit presence state machine, and reusable GPUI transitions.

use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Styled, Window, div, ease_in_out, ease_out_quint, px,
};
use gpui_macos_theme::ActiveTheme;

/// Linearly interpolates between `from` and `to` without clamping `t`.
#[inline]
pub fn lerp_f32(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Linearly interpolates between `from` and `to`, clamping `t` into `0.0..=1.0`.
#[inline]
pub fn lerp_clamped(from: f32, to: f32, t: f32) -> f32 {
    lerp_f32(from, to, t.clamp(0.0, 1.0))
}

/// Interpolates two [`Hsla`] colors using shortest-arc hue blending and clamped `t`.
pub fn lerp_hsla(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let mut dh = to.h - from.h;
    if dh > 0.5 {
        dh -= 1.0;
    } else if dh < -0.5 {
        dh += 1.0;
    }
    let h = (from.h + dh * t).rem_euclid(1.0);
    Hsla {
        h,
        s: lerp_f32(from.s, to.s, t).clamp(0.0, 1.0),
        l: lerp_f32(from.l, to.l, t).clamp(0.0, 1.0),
        a: lerp_f32(from.a, to.a, t).clamp(0.0, 1.0),
    }
}

/// Style preset for [`PageTransition`] and [`AnimatedPresence`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransitionKind {
    /// Pure opacity fade.
    Fade,
    /// Opacity fade combined with a subtle vertical lift.
    #[default]
    SlideUp,
    /// Opacity fade combined with a subtle horizontal slide.
    SlideHorizontal,
    /// Subtle vertical drop (ideal for anchored popovers and context menus).
    SlideDown,
}

/// Computes `(opacity, offset_px)` for a normalized progress value in `0.0..=1.0`.
///
/// At `progress = 0.0` the element is hidden and offset; at `progress = 1.0` it is
/// fully visible at offset `0.0`.
pub fn transition_metrics(kind: TransitionKind, progress: f32, distance_px: f32) -> (f32, f32) {
    let p = progress.clamp(0.0, 1.0);
    let remaining = 1.0 - p;
    let offset = match kind {
        TransitionKind::Fade => 0.0,
        TransitionKind::SlideUp | TransitionKind::SlideHorizontal => distance_px * remaining,
        TransitionKind::SlideDown => -distance_px * remaining,
    };
    (p, offset)
}

/// Lifecycle phase of an enter/exit animated element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresencePhase {
    /// Fully unmounted (zero layout and hit-testing cost).
    Hidden,
    /// Animating from hidden (`0.0`) toward visible (`1.0`).
    Entering,
    /// Fully settled and visible (`1.0`).
    Visible,
    /// Animating from visible (`1.0`) toward hidden (`0.0`) before unmounting.
    Exiting,
}

/// Deterministic state machine tracking enter/exit transitions with smooth mid-flight reversal.
#[derive(Debug, Clone, Copy)]
pub struct PresenceTracker {
    phase: PresencePhase,
    phase_start: Instant,
    start_progress: f32,
    progress: f32,
    target_open: bool,
}

impl PresenceTracker {
    /// Creates a new tracker initialized at `now` for the requested visibility.
    ///
    /// When `open` is `true`, the tracker starts in [`PresencePhase::Entering`] so newly
    /// mounted overlays animate in immediately (unless `enter_duration` is zero).
    pub fn new(open: bool, now: Instant) -> Self {
        Self {
            phase: if open {
                PresencePhase::Entering
            } else {
                PresencePhase::Hidden
            },
            phase_start: now,
            start_progress: 0.0,
            progress: 0.0,
            target_open: open,
        }
    }

    /// Returns the current lifecycle phase.
    pub fn phase(&self) -> PresencePhase {
        self.phase
    }

    /// Returns the current normalized linear progress in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Returns `true` when the element should remain mounted in the view tree.
    pub fn is_mounted(&self) -> bool {
        !matches!(self.phase, PresencePhase::Hidden)
    }

    /// Returns `true` while an enter or exit frame advance is in progress.
    pub fn is_animating(&self) -> bool {
        matches!(self.phase, PresencePhase::Entering | PresencePhase::Exiting)
    }

    /// Synchronizes the tracker with the desired `open` state at timestamp `now`.
    ///
    /// If `open` flips mid-flight, the transition reverses smoothly from the current
    /// progress instead of snapping to `0.0` or `1.0`. Passing `Duration::ZERO` snaps
    /// immediately (used for `reduce_motion`).
    pub fn sync(
        &mut self,
        open: bool,
        now: Instant,
        enter_duration: Duration,
        exit_duration: Duration,
    ) {
        // Handle target change first (including mid-flight reversal).
        if open != self.target_open {
            self.target_open = open;
            if open {
                if enter_duration.is_zero() {
                    self.phase = PresencePhase::Visible;
                    self.progress = 1.0;
                    self.start_progress = 1.0;
                    self.phase_start = now;
                    return;
                }
                self.start_progress = self.progress;
                self.phase = PresencePhase::Entering;
                self.phase_start = now;
            } else if !self.is_mounted() || exit_duration.is_zero() {
                self.phase = PresencePhase::Hidden;
                self.progress = 0.0;
                self.start_progress = 0.0;
                self.phase_start = now;
                return;
            } else {
                self.start_progress = self.progress;
                self.phase = PresencePhase::Exiting;
                self.phase_start = now;
            }
        }

        // Advance active transition.
        match self.phase {
            PresencePhase::Hidden => {
                self.progress = 0.0;
            }
            PresencePhase::Visible => {
                self.progress = 1.0;
            }
            PresencePhase::Entering => {
                if enter_duration.is_zero() {
                    self.phase = PresencePhase::Visible;
                    self.progress = 1.0;
                    return;
                }
                let remaining = (1.0 - self.start_progress).max(f32::EPSILON);
                let effective_dur = enter_duration.as_secs_f32() * remaining;
                let elapsed = now.saturating_duration_since(self.phase_start).as_secs_f32();
                if elapsed >= effective_dur {
                    self.phase = PresencePhase::Visible;
                    self.progress = 1.0;
                } else {
                    let frac = (elapsed / effective_dur).clamp(0.0, 1.0);
                    self.progress = lerp_f32(self.start_progress, 1.0, frac);
                }
            }
            PresencePhase::Exiting => {
                if exit_duration.is_zero() {
                    self.phase = PresencePhase::Hidden;
                    self.progress = 0.0;
                    return;
                }
                let remaining = self.start_progress.max(f32::EPSILON);
                let effective_dur = exit_duration.as_secs_f32() * remaining;
                let elapsed = now.saturating_duration_since(self.phase_start).as_secs_f32();
                if elapsed >= effective_dur {
                    self.phase = PresencePhase::Hidden;
                    self.progress = 0.0;
                } else {
                    let frac = (elapsed / effective_dur).clamp(0.0, 1.0);
                    self.progress = lerp_f32(self.start_progress, 0.0, frac);
                }
            }
        }
    }
}

/// Applies enter/exit fade & subtle slide transitions around a conditionally shown element.
///
/// The wrapped `content` stays mounted while exiting until the exit duration completes,
/// then unmounts cleanly so it no longer intercepts layout or pointer events.
#[derive(IntoElement)]
pub struct AnimatedPresence {
    id: ElementId,
    open: bool,
    kind: TransitionKind,
    distance_px: f32,
    enter_duration: Option<Duration>,
    exit_duration: Option<Duration>,
    content: AnyElement,
}

impl AnimatedPresence {
    /// Creates an animated presence wrapper keyed by `id`.
    pub fn new(id: impl Into<ElementId>, open: bool, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            open,
            kind: TransitionKind::SlideUp,
            distance_px: 10.0,
            enter_duration: None,
            exit_duration: None,
            content: content.into_any_element(),
        }
    }

    /// Sets the transition style (default: [`TransitionKind::SlideUp`]).
    pub fn kind(mut self, kind: TransitionKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the travel distance in logical pixels for sliding transitions.
    pub fn distance(mut self, distance_px: f32) -> Self {
        self.distance_px = distance_px;
        self
    }

    /// Overrides the enter duration (defaults to `cx.theme().motion.duration_page`).
    pub fn enter_duration(mut self, duration: Duration) -> Self {
        self.enter_duration = Some(duration);
        self
    }

    /// Overrides the exit duration (defaults to `cx.theme().motion.duration_exit`).
    pub fn exit_duration(mut self, duration: Duration) -> Self {
        self.exit_duration = Some(duration);
        self
    }
}

impl RenderOnce for AnimatedPresence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = cx.theme().motion;
        let reduce = cx.reduce_motion();
        let enter_dur = if reduce {
            Duration::ZERO
        } else {
            self.enter_duration.unwrap_or(motion.duration_page)
        };
        let exit_dur = if reduce {
            Duration::ZERO
        } else {
            self.exit_duration.unwrap_or(motion.duration_exit)
        };

        let now = Instant::now();
        let state = window.use_keyed_state(
            ElementId::Name(format!("{:?}-presence", self.id).into()),
            cx,
            |_, _| PresenceTracker::new(self.open, now),
        );

        let (mounted, animating, phase, raw_progress) = state.update(cx, |tracker, _| {
            tracker.sync(self.open, now, enter_dur, exit_dur);
            (
                tracker.is_mounted(),
                tracker.is_animating(),
                tracker.phase(),
                tracker.progress(),
            )
        });

        if !mounted {
            return div().into_any_element();
        }

        if animating {
            window.request_animation_frame();
        }

        let eased = match phase {
            PresencePhase::Entering => ease_out_quint()(raw_progress),
            PresencePhase::Exiting => ease_in_out(raw_progress),
            PresencePhase::Visible => 1.0,
            PresencePhase::Hidden => 0.0,
        };
        let (opacity, offset) = transition_metrics(self.kind, eased, self.distance_px);

        let mut wrapper = div().id(self.id).w_full().opacity(opacity);
        match self.kind {
            TransitionKind::Fade => {}
            TransitionKind::SlideUp | TransitionKind::SlideDown => {
                wrapper = wrapper.mt(px(offset));
            }
            TransitionKind::SlideHorizontal => {
                wrapper = wrapper.ml(px(offset));
            }
        }

        wrapper.child(self.content).into_any_element()
    }
}

/// Lightweight enter-transition wrapper for switching pages or tab panels.
///
/// Pass a distinct `id` per active page (for example, `format!("page-{:?}", self.page)`)
/// so GPUI runs the enter animation on every route change.
#[derive(IntoElement)]
pub struct PageTransition {
    id: ElementId,
    kind: TransitionKind,
    distance_px: f32,
    duration: Option<Duration>,
    content: AnyElement,
}

impl PageTransition {
    /// Creates a page transition container keyed by `id`.
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            kind: TransitionKind::SlideUp,
            distance_px: 8.0,
            duration: None,
            content: content.into_any_element(),
        }
    }

    /// Sets the transition style (default: [`TransitionKind::SlideUp`]).
    pub fn kind(mut self, kind: TransitionKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the travel distance in logical pixels.
    pub fn distance(mut self, distance_px: f32) -> Self {
        self.distance_px = distance_px;
        self
    }

    /// Overrides the transition duration (defaults to `cx.theme().motion.duration_page`).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }
}

impl RenderOnce for PageTransition {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let duration = self
            .duration
            .unwrap_or_else(|| cx.theme().motion.duration_page);
        let kind = self.kind;
        let distance = self.distance_px;

        div()
            .id(self.id.clone())
            .w_full()
            .child(self.content)
            .with_animation(
                self.id,
                Animation::new(duration).with_easing(ease_out_quint()),
                move |el, delta| {
                    let (opacity, offset) = transition_metrics(kind, delta, distance);
                    let el = el.opacity(opacity);
                    match kind {
                        TransitionKind::Fade => el,
                        TransitionKind::SlideUp | TransitionKind::SlideDown => el.mt(px(offset)),
                        TransitionKind::SlideHorizontal => el.ml(px(offset)),
                    }
                },
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_and_clamped_work() {
        assert_eq!(lerp_f32(10.0, 20.0, 0.0), 10.0);
        assert_eq!(lerp_f32(10.0, 20.0, 0.5), 15.0);
        assert_eq!(lerp_f32(10.0, 20.0, 1.0), 20.0);
        assert_eq!(lerp_f32(10.0, 20.0, 1.5), 25.0);
        assert_eq!(lerp_clamped(10.0, 20.0, -0.5), 10.0);
        assert_eq!(lerp_clamped(10.0, 20.0, 1.5), 20.0);
    }

    #[test]
    fn lerp_hsla_takes_shortest_hue_arc_and_clamps() {
        let red_low = Hsla {
            h: 0.95,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let red_high = Hsla {
            h: 0.05,
            s: 1.0,
            l: 0.5,
            a: 0.0,
        };
        let mid = lerp_hsla(red_low, red_high, 0.5);
        assert!(mid.h < 0.001 || mid.h > 0.999, "expected hue near 0, got {}", mid.h);
        assert!((mid.a - 0.5).abs() < 1e-5);

        let over = lerp_hsla(red_low, red_high, 2.0);
        assert_eq!(over.a, 0.0);
    }

    #[test]
    fn transition_metrics_endpoints_and_directions() {
        assert_eq!(transition_metrics(TransitionKind::Fade, 0.0, 10.0), (0.0, 0.0));
        assert_eq!(transition_metrics(TransitionKind::Fade, 1.0, 10.0), (1.0, 0.0));
        assert_eq!(
            transition_metrics(TransitionKind::SlideUp, 0.0, 10.0),
            (0.0, 10.0)
        );
        assert_eq!(
            transition_metrics(TransitionKind::SlideUp, 0.5, 10.0),
            (0.5, 5.0)
        );
        assert_eq!(
            transition_metrics(TransitionKind::SlideDown, 0.0, 8.0),
            (0.0, -8.0)
        );
        assert_eq!(
            transition_metrics(TransitionKind::SlideHorizontal, 1.2, 8.0),
            (1.0, 0.0)
        );
    }

    #[test]
    fn presence_enter_visible_exit_hidden_lifecycle() {
        let t0 = Instant::now();
        let enter = Duration::from_millis(200);
        let exit = Duration::from_millis(100);

        let mut p = PresenceTracker::new(false, t0);
        assert_eq!(p.phase(), PresencePhase::Hidden);
        assert!(!p.is_mounted());
        assert_eq!(p.progress(), 0.0);

        // Begin entering
        p.sync(true, t0, enter, exit);
        assert_eq!(p.phase(), PresencePhase::Entering);
        assert!(p.is_mounted());
        assert!(p.is_animating());
        assert_eq!(p.progress(), 0.0);

        // Halfway through enter
        p.sync(true, t0 + Duration::from_millis(100), enter, exit);
        assert_eq!(p.phase(), PresencePhase::Entering);
        assert!((p.progress() - 0.5).abs() < 0.05);

        // Finish entering
        p.sync(true, t0 + Duration::from_millis(200), enter, exit);
        assert_eq!(p.phase(), PresencePhase::Visible);
        assert!(!p.is_animating());
        assert_eq!(p.progress(), 1.0);

        // Begin exiting
        let t_exit = t0 + Duration::from_millis(300);
        p.sync(false, t_exit, enter, exit);
        assert_eq!(p.phase(), PresencePhase::Exiting);
        assert!(p.is_mounted());
        assert!(p.is_animating());

        // Halfway through exit
        p.sync(false, t_exit + Duration::from_millis(50), enter, exit);
        assert_eq!(p.phase(), PresencePhase::Exiting);
        assert!((p.progress() - 0.5).abs() < 0.05);

        // Finish exiting -> unmounted
        p.sync(false, t_exit + Duration::from_millis(100), enter, exit);
        assert_eq!(p.phase(), PresencePhase::Hidden);
        assert!(!p.is_mounted());
        assert!(!p.is_animating());
        assert_eq!(p.progress(), 0.0);
    }

    #[test]
    fn presence_reverses_smoothly_mid_flight() {
        let t0 = Instant::now();
        let enter = Duration::from_millis(200);
        let exit = Duration::from_millis(200);

        let mut p = PresenceTracker::new(true, t0);
        // Advance enter to ~0.4
        let t1 = t0 + Duration::from_millis(80);
        p.sync(true, t1, enter, exit);
        let mid_enter = p.progress();
        assert!((mid_enter - 0.4).abs() < 0.05);

        // Reverse to closing mid-enter: progress should NOT jump to 1.0
        p.sync(false, t1, enter, exit);
        assert_eq!(p.phase(), PresencePhase::Exiting);
        assert!((p.progress() - mid_enter).abs() < 0.02);

        // Advance half of remaining exit duration (0.4 * 200 = 80ms -> halfway = 40ms)
        let t2 = t1 + Duration::from_millis(40);
        p.sync(false, t2, enter, exit);
        let mid_exit = p.progress();
        assert!((mid_exit - mid_enter * 0.5).abs() < 0.05);

        // Reverse back to open mid-exit: should resume from mid_exit without snapping to 0.0
        p.sync(true, t2, enter, exit);
        assert_eq!(p.phase(), PresencePhase::Entering);
        assert!((p.progress() - mid_exit).abs() < 0.02);
    }

    #[test]
    fn presence_zero_duration_snaps_for_reduce_motion() {
        let t0 = Instant::now();
        let mut p = PresenceTracker::new(false, t0);

        p.sync(true, t0, Duration::ZERO, Duration::ZERO);
        assert_eq!(p.phase(), PresencePhase::Visible);
        assert_eq!(p.progress(), 1.0);
        assert!(!p.is_animating());

        p.sync(false, t0, Duration::ZERO, Duration::ZERO);
        assert_eq!(p.phase(), PresencePhase::Hidden);
        assert_eq!(p.progress(), 0.0);
        assert!(!p.is_mounted());
    }
}
