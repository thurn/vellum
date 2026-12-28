//! What other permanents and effects say of activating power-up abilities.
//!
//! Implements: none. Reads the rule changes about power-up, which `casting::power_up` implements.

use crate::continuous::land_plays;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::ObjectAbility;

/// Whether `player` may begin to activate `ability`, a power-up ability of the object in `slot`:
/// nothing says that power-up abilities can't be activated, and it has activations left. It has
/// one (see [CR 702.193a]: "Activate this ability only once.") and one more for each that an effect
/// adds. Read only as a power-up ability is offered or planned.
///
/// [CR 702.193a]: https://yawgatog.com/resources/magic-rules/#R702193a
#[cold]
#[inline(never)]
pub(crate) fn power_up_open<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    if !t.rules_of(RuleKind::CantActivatePowerUp).is_empty()
        && land_plays::power_ups_banned(s, t, player)
    {
        return false;
    }
    !s.used_once(t, slot, ability)
        || (!t.rules_of(RuleKind::ExtraPowerUpActivations).is_empty()
            && s.uses_of_once(t, slot, ability)
                <= u64::from(land_plays::extra_power_up_activations(s, t, player)))
}
