//! What other permanents and effects say of activating power-up abilities, and the count of those
//! a player activated this turn, for "the first power-up ability you activate during each of your
//! turns" ([`vellum_card::CostedAbilities::FirstPowerUpFree`]).
//!
//! Implements: none. Reads the rule changes about power-up, which `casting::power_up` implements.

use vellum_kernel::trackers::Count;

use crate::continuous::land_plays;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::{Limit, ObjectAbility, Span};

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

/// Whether a card of the game asks which power-up ability is a player's first of the turn, so that
/// they are counted. One load of the table.
#[inline]
pub(super) fn asks_for_first(t: &GameTable) -> bool {
    (t.tally_place(Count::PowerUpActivations, Span::ThisTurn)).is_some()
}

/// Counts the ability on top of the stack if it is a power-up ability, for the player who has just
/// activated it, its costs paid (see [CR 602.2b]): "The remainder of the process for activating an
/// ability is identical to the process for casting a spell listed in rules 601.2b-i." One whose
/// activation is taken back is not counted, and one whose full cost was paid is. Only in a game
/// with a card that asks for the first of a turn.
///
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
#[inline]
pub(crate) fn power_up_activated<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if asks_for_first(t) {
        count_power_up(s, t)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn count_power_up<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    if entry
        .ability_in(t)
        .is_none_or(|ability| ability.limit() != Limit::PowerUp)
    {
        return Ok(());
    }
    let player = entry.controller();
    s.count(t, Count::PowerUpActivations, player)?;
    // A static ability may read a count of the turn.
    crate::continuous::layers::rederive(s, t)
}
