//! Ergonomic modifier traits, layout helpers, calendar math, and overlay utilities for `gpui-macos`.

mod calendar;
mod callbacks;
mod layout;
mod motion;
mod overlay;
mod traits;

pub use calendar::{MacDate, MacTime, day_of_week, days_in_month, is_leap_year};
pub use callbacks::CallbackExt;
pub use layout::{hstack, spacer, vstack};
pub use motion::{
    AnimatedPresence, PageTransition, PresencePhase, PresenceTracker, TransitionKind, lerp_clamped,
    lerp_f32, lerp_hsla, transition_metrics,
};
pub use overlay::{Backdrop, focus_ring};
pub use traits::{Disableable, Iconable, Selectable, Sizable, Tooltipable};
