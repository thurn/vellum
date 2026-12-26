//! Where a rolled d20 and its number stand as they play. As Arena's does, the die is thrown from
//! its roller's life total, lands beside the ability on the stack, level with that player's
//! creatures, shows its number large for a moment, and then lies still with it.

use game_play::notice::Announced;
use game_table::table::{HudAnchor, Table, row_area};
use glam::{Vec2, Vec3};
use kit_base::tokens::{ratio, size, space};
use kit_frame::frame::Anchor;
use kit_ui::element::{FloatId, floats};
use kit_ui::layout::FloatLook;
use vellum_protocol::protocol::{RowName, Side};

use super::{opacity, progress};

/// Where the float `id`, the die or its number, stands at `now`, and how it is drawn.
pub(super) fn pose(
    table: &Table,
    id: FloatId,
    roller: Side,
    compact: bool,
    announced: &Announced,
    now: u64,
) -> (Anchor, FloatLook) {
    let units = if compact {
        ratio::DIE_COMPACT_SCALE
    } else {
        1.0
    };
    let through = progress(announced, now);
    let thrown = (through / ratio::DIE_LANDS_AT).min(1.0);
    // It leaves the roller's side fast and slows as it comes to rest.
    let travelled = 1.0 - (1.0 - thrown).powi(3);
    let start = table.life_centre(roller);
    let at = start.lerp(landing(table, roller, size::DIE * units), travelled);
    let middle = table.middle();
    let offset = at - Vec2::new(middle.x, middle.y);
    let anchor = HudAnchor::Middle.at(Vec2::ZERO, Vec2::splat(0.5), offset);
    let shown = opacity(announced, now);
    let look = if id == floats::DIE_RESULT {
        // The number is not known until the die has landed.
        let landed = through >= ratio::DIE_LANDS_AT;
        FloatLook {
            opacity: if landed { shown } else { 0.0 },
            scale: units * result_scale(through),
            ..FloatLook::default()
        }
    } else {
        FloatLook {
            opacity: shown,
            scale: units,
            icon_progress: travelled,
            ..FloatLook::default()
        }
    };
    (anchor, look)
}

/// How large the number is against the size it swells to: whole while it stands over the die,
/// then shrinking onto the die's front face.
fn result_scale(through: f32) -> f32 {
    let from = ratio::DIE_RESULT_HOLDS_TO;
    let shrunk = ((through - from) / (ratio::DIE_RESULT_RESTS_AT - from)).clamp(0.0, 1.0);
    1.0 + (ratio::DIE_RESULT_REST - 1.0) * shrunk
}

/// The point where a die `side` points wide comes to rest: just left of the stack and level
/// with `roller`'s creatures. In a banded layout, whose rows fill the width, it is in the middle
/// band, left of the stack where the stack has a column there.
fn landing(table: &Table, roller: Side, side: f32) -> Vec2 {
    let (layout, camera) = (table.layout(), table.camera());
    let middle = table.middle();
    let centre = Vec2::new(
        middle.x + middle.width / 2.0,
        middle.y + middle.height / 2.0,
    );
    let beside = |(low, _): (Vec2, Vec2)| low.x - space::L - side / 2.0;
    if layout.bands.is_some() {
        let x = layout.stack_reservation(camera).map_or(centre.x, beside);
        return Vec2::new(x, centre.y);
    }
    let (_, row) = row_area((layout, camera), roller, RowName::Creatures);
    Vec2::new(
        layout.stack_front(camera).map_or(centre.x, beside),
        camera.to_screen(Vec3::new(0.0, row, 0.0)).y,
    )
}
