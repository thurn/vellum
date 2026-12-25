//! The chevrons beside a player's speed (`game_hud::hud::badges::speed`), each a wide arrowhead
//! pointing up or down.

use kit_base::atlas::IconId;
use kit_base::atlas::artwork::{Artwork, Shape};

use super::icons::{filled, stroked};
use crate::widgets::icons::{
    CHEVRON_SIDE, SMALL_CHEVRON_SIDE, SPEED_DOWN, SPEED_DOWN_OUTLINED, SPEED_DOWN_SMALL, SPEED_UP,
    SPEED_UP_OUTLINED, SPEED_UP_SMALL,
};

const UP: &str = "M12 5 L22 13 V19 L12 11 L2 19 V13 Z";
const DOWN: &str = "M12 19 L22 11 V5 L12 13 L2 5 V11 Z";
/// The outline's width, of the 24 units its view box is wide.
const LINE: f32 = 1.2;

const fn chevron(icon: IconId, size: u16, shapes: &'static [Shape]) -> Artwork {
    Artwork {
        icon,
        size,
        view: [0.0, 0.0, 24.0, 24.0],
        shapes,
    }
}

/// The chevrons, then the corner badge whose ID follows theirs, in ID order.
pub(super) const ALL: [Artwork; 7] = [
    chevron(SPEED_UP, CHEVRON_SIDE, &[filled(UP)]),
    chevron(SPEED_DOWN, CHEVRON_SIDE, &[filled(DOWN)]),
    chevron(SPEED_UP_OUTLINED, CHEVRON_SIDE, &[stroked(UP, LINE)]),
    chevron(SPEED_DOWN_OUTLINED, CHEVRON_SIDE, &[stroked(DOWN, LINE)]),
    chevron(SPEED_UP_SMALL, SMALL_CHEVRON_SIDE, &[filled(UP)]),
    chevron(SPEED_DOWN_SMALL, SMALL_CHEVRON_SIDE, &[filled(DOWN)]),
    super::corner::PLOTTED,
];
