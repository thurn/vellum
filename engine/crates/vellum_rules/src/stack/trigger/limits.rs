//! How often a triggered ability may trigger in a turn: "This ability triggers only once each
//! turn", "Do this only once each turn" and "for the first time each turn".
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{AbilityRef, State, TriggeredAbility};
use crate::table::GameTable;

use super::MatchedEvent;

/// Whether a triggered ability that triggers only once each turn
/// ([`crate::card::Ability::triggers_once_each_turn`]) may trigger now, recording that it has
/// if so: its source has not had it trigger this turn. The record is the one an activated
/// ability's "Activate only once each turn" keeps, which the turn clears. An ability with no
/// source object has nothing to keep it on and always triggers. Asked only in a game whose
/// table has [`Capability::AbilityUsedThisTurn`], which such an ability sets.
///
/// No rule defines the sentence; speed's ability uses it (see [CR 702.179d]): "This ability
/// triggers only once each turn."
///
/// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
#[cold]
#[inline(never)]
pub(super) fn first_this_turn<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<bool, Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(true);
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if s.ability_used_this_turn(source.slot, ability) {
        return Ok(false);
    }
    s.mark_ability_used(source.slot, ability)?;
    Ok(true)
}

/// Whether a triggered ability that says "Do this only once each turn"
/// ([`crate::card::Ability::do_only_once_each_turn`]) may trigger now: its source's
/// controller has not taken its action this turn ([CR 603.2h]): "A triggered ability may
/// have an instruction followed by “Do this only once each turn.” This ability triggers only
/// if its source’s controller has not yet taken the indicated action that turn." The action
/// is recorded on the source as the ability resolves ([`took_action_once`]), in the record
/// an activated ability's "Activate only once each turn" keeps, which the turn clears. Nothing
/// is recorded here, so a trigger whose action is declined leaves the ability free to trigger
/// again. An ability with no source object always triggers.
///
/// [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h
#[cold]
#[inline(never)]
pub(crate) fn action_not_taken<L: Layout>(
    s: &State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return true;
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    !s.ability_used_this_turn(source.slot, ability)
}

/// Records that the controller of a resolving "Do this only once each turn" ability took its
/// action, answering yes or paying, so the ability doesn't trigger again this turn (see
/// [`action_not_taken`]). Kept on the ability's source while it is the same object; a source
/// that has left is a new object, whose ability may trigger.
#[cold]
#[inline(never)]
pub(crate) fn took_action_once<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<(), Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(());
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if !s.ability_used_this_turn(source.slot, ability) {
        s.mark_ability_used(source.slot, ability)?;
    }
    Ok(())
}

/// Whether a triggered ability that says "for the first time each turn"
/// ([`crate::card::Ability::first_time_each_turn`]) triggers on `e`, an event that matched its
/// whole trigger. For a player's life gain or loss, it is that player's first this turn: the
/// gain says so, and a loss is the first when all the life the player lost this turn is the
/// life this loss took, which the count already holds. Combat damage is one loss for each
/// player in each damage step. Attended Healer's ruling: "An ability that triggers whenever
/// you gain life 'for the first time each turn' won't trigger if you gain life during a turn
/// before the permanent with that ability is on the battlefield, even if you gain life again
/// later in the turn."
///
/// For becoming the target of a spell or ability, it is a first time where no player the trigger
/// names controlled a spell or ability that targeted the object earlier this turn, which the
/// object remembers of each player ([`crate::casting::targeted`]). Seedglaive Mentor's ruling:
/// "that ability will trigger if that creature hasn't yet been the target of a spell or ability
/// you control this turn." So a player who has just gained control of the creature is asked about
/// their own spells and abilities alone, the one that gave them control among them.
///
/// For any other event that happens to the ability's own object, its first is the first since the
/// turn began that the object had the ability, which the object records as an activated
/// ability's "Activate only once each turn" does, and the turn clears. The record is written
/// before any intervening "if" is checked, so a first time whose condition is false still uses
/// it up. No rule defines the phrase.
#[cold]
#[inline(never)]
pub(super) fn first_time<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
) -> Result<bool, Full> {
    if let MatchedEvent::LifeGained { first, .. } = *e {
        return Ok(first);
    }
    if let MatchedEvent::LifeLost { player, amount } = *e {
        return Ok(s
            .counted(
                t,
                crate::state::Count::LifeLost,
                vellum_card::Span::ThisTurn,
                player,
            )
            .to_i64()
            == amount.to_i64());
    }
    if let MatchedEvent::Targeted { object, .. } = *e
        && let Some(trigger) = super::ability(t, of).trigger()
        && trigger.event.targets_with_either()
    {
        let you = of.controller.seat();
        return Ok(!Seat::ALL
            .into_iter()
            .any(|by| is_for(&trigger.whose, by, you) && s.targeted_by(object.slot, by)));
    }
    first_this_turn(s, of)
}
