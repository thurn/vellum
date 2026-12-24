//! Where a player's speed stands on a table with room for it at its left edge, as Arena places
//! it: the opponent's `4KQXE9AfCUs` 24:36, the viewer's `LlEZQipqraI` 33:27.

use glam::Vec2;
use kit_base::data::profiles::anchored::SpeedTile;
use kit_base::geometry::{Rect, Window};
use kit_base::tokens::{size, space};

/// The tile of the player whose life total is at `life`, in normalized device coordinates: the
/// plate with the number, and its chevrons right of it. `left` is the left edge of their region,
/// in logical points, on a table of more than two players.
pub(crate) fn tile(data: SpeedTile, window: Window, life: Vec2, left: Option<f32>) -> Rect {
    let (width, height) = (size::SPEED_PLATE_WIDTH, size::SPEED_PLATE_HEIGHT);
    let window_height = window.size.height;
    // A player in the table's top row has their life total above the middle of the window.
    let y = if life.y <= 0.0 {
        data.near_foot * window_height - height
    } else {
        let middle = if left.is_some() {
            data.far_grid
        } else {
            data.far
        };
        middle * window_height - height / 2.0
    };
    let left = left.unwrap_or(0.0);
    let least = left.max(window.safe_area.left) + space::S;
    Rect {
        x: (left + data.middle * window.size.width - width / 2.0).max(least),
        y,
        width: width + space::S + size::SPEED_CHEVRONS_WIDTH,
        height,
    }
}
