//! Conditions read for an object as it enters the battlefield.
//!
//! Implements: none. Coordinates with [`crate::replacement`], which declares the entering rules.

use vellum_card::Condition;

use super::scene::Registers;
use super::{of_player, with_registers};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether `condition` holds for the object in `slot` as it enters the battlefield under
/// `player`, where X is `x`, the one chosen for the spell that becomes it, and 0 for an object
/// that was not cast (see [CR 107.3m]): "the value of X for that ability is the same as the value of
/// X for that spell".
///
/// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
#[cold]
#[inline(never)]
pub(crate) fn holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    condition: &Condition,
    x: L::Count,
) -> bool {
    let subject = of_player(s, t, slot, player);
    let registers = Registers {
        paid_x: Some(x),
        ..Registers::default()
    };
    with_registers(s, t, &subject, &registers, None, |scene| {
        scene.holds(condition)
    })
}
