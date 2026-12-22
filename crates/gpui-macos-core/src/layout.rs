//! Concise SwiftUI-inspired layout helpers wrapping GPUI's `div()`.

use gpui::{Div, Styled, div};

/// Horizontal flex stack centered vertically (`flex().flex_row().items_center()`).
#[inline]
pub fn hstack() -> Div {
    div().flex().flex_row().items_center()
}

/// Vertical flex stack (`flex().flex_col()`).
#[inline]
pub fn vstack() -> Div {
    div().flex().flex_col()
}

/// Flexible spacer pushing sibling elements apart (`flex_1()`).
#[inline]
pub fn spacer() -> Div {
    div().flex_1()
}
