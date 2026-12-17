//! The arithmetic of a slider that sets a level from 0 to 100, such as the music's volume: a drag
//! along it, or a press on it, sets the level in steps of 5, and while it has the focus the left
//! and right keys move it by 5 (`Client::point` and `Client::key`). The Amethyst slider
//! (`widgets::amethyst`) draws it.

use kit_base::tokens::{ratio, size};

/// How far a level moves for one step of a drag or one key.
pub const STEP: u8 = 5;

/// The level from 0 to 100 a pointer at `x` sets on a slider whose box runs from `left` for
/// `width` points: where the thumb's centre would be, in steps of `STEP`.
#[must_use]
pub fn level_at(x: f32, left: f32, width: f32) -> u8 {
    level_with_thumb(x, left, width, size::SLIDER_THUMB)
}

pub(super) fn level_with_thumb(x: f32, left: f32, width: f32, thumb: f32) -> u8 {
    let room = (width - thumb).max(1.0);
    let share = ((x - left - thumb / 2.0) / room).clamp(0.0, 1.0);
    let step = f32::from(STEP);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let level = ((share * ratio::PERCENT / step).round() * step) as u8;
    level
}
