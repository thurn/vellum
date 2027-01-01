//! The cleanup step: its discards, the end of damage and of what lasts until end of turn, and what
//! comes after it.
//!
//! Implements: CR 514

use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{Duration, Pending, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::mana_memory::Keeps;
use vellum_kernel::memos::ObjectMarks;
use vellum_kernel::rule_changes::RuleKind;

use super::{advance_plan, begin_step, begin_turn, unspent};

/// Continues after a cleanup that needed no priority (see CR 514.3a).
#[cold]
#[inline(never)]
pub(crate) fn finish_planned_cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    empty_after_cleanup(s, t, sink)?;
    if let Some(step) = advance_plan(s, t, sink)? {
        begin_step(s, t, sink, step)
    } else {
        begin_turn(s, t, sink)
    }
}

/// [`finish_planned_cleanup`] in a game with no turn plan: the cleanup step that gave no
/// player priority ends and the next turn begins.
#[inline]
pub(crate) fn finish_unplanned_cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    empty_after_cleanup(s, t, sink)?;
    begin_turn(s, t, sink)
}

/// [`finish_planned_cleanup`] or [`finish_unplanned_cleanup`] up to the next turn: whether the
/// caller still has that turn to begin, rather than a planned step of this one having begun.
#[cold]
#[inline(never)]
pub(crate) fn finish_cleanup_before_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    empty_after_cleanup(s, t, sink)?;
    if t.can(Capability::TurnStructure)
        && let Some(step) = advance_plan(s, t, sink)?
    {
        begin_step(s, t, sink, step)?;
        return Ok(false);
    }
    Ok(true)
}

/// Empties the mana pools as a cleanup step that gave no player priority ends (see CR 500.5).
/// Only mana kept through the end step can still be there, so a game with no card that keeps
/// mana pays one test.
#[inline]
fn empty_after_cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can_either(Capability::RemembersMana, Capability::KeepsUnspentMana) {
        unspent::empty_pools(s, t, sink, Keeps::default())?;
    }
    Ok(())
}

/// The cleanup step's first turn-based action
/// ([CR 514.1](https://yawgatog.com/resources/magic-rules/#R5141)): "if the active player's
/// hand contains more cards than their maximum hand size (normally seven), they discard enough
/// cards to reduce their hand size to that number." The discards are decisions, one card at a
/// time; [`finish_cleanup`] follows them.
pub(super) fn cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if cleanup_discards(s, t) > 0 {
        s.ask(Pending::Discard(0));
    } else {
        finish_cleanup(s, t, sink)?;
    }
    Ok(())
}

/// How many cards the player who discards now still has to discard in the cleanup step
/// ([`cleanup_discarder`]).
pub fn cleanup_discards<L: Layout>(s: &State<L>, t: &GameTable) -> u32 {
    cleanup_discarder(s, t).map_or(0, |(_, count)| count)
}

/// The active player who discards now in the cleanup step (CR 514.1) and how many cards they still
/// have to, or `None` once nobody has. Where teams share their turns, each active player discards
/// down to their own maximum hand size, in seat order.
pub(crate) fn cleanup_discarder<L: Layout>(s: &State<L>, t: &GameTable) -> Option<(Seat, u32)> {
    (s.active_players().in_seat_order())
        .map(|player| (player, over_maximum(s, t, player)))
        .find(|&(_, count)| count > 0)
}

/// The cards in the hand of `player` over their maximum hand size, none for a hand within it.
pub(crate) fn over_maximum<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u32 {
    s.hand_size(player)
        .saturating_sub(rule_change::maximum_hand(s, t, player))
}

/// Discards one card in the cleanup step, finishing the step once the hand is small enough.
///
/// See [CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a): "To discard a card, move
/// it from its owner's hand to that player's graveyard."
pub(crate) fn cleanup_discard<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    // A card with no owner is in a shared library or graveyard, not in a hand, so it
    // cannot be discarded.
    let Some(discarder) = s.object(slot).owner() else {
        return Ok(());
    };
    let count = if let Pending::Discard(n) = s.pending() {
        n.saturating_add(1)
    } else {
        1
    };
    event::move_one_by(
        s,
        t,
        sink,
        discarder,
        slot,
        Zone::Graveyard,
        Reason::Discard,
    )?;
    if t.listens_anywhere().hears(event::EventKind::DiscardBatch) {
        s.mark(slot, ObjectMarks::DISCARDED_IN_CLEANUP)?;
    }
    if over_maximum(s, t, discarder) == 0 {
        finish_discards(s, t, sink, discarder, count)
    } else {
        s.ask(Pending::Discard(count));
        Ok(())
    }
}

/// Goes on with the cleanup step once `discarder`, who discarded `count` cards in it, has no
/// more to discard. An active player after them who has cards to discard is asked first.
pub(crate) fn finish_discards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    discarder: Seat,
    count: u16,
) -> Result<(), Full> {
    s.settle_question();
    if count > 0 && t.listens_anywhere().hears(event::EventKind::DiscardBatch) {
        let cards = s.take_discarded_in_cleanup();
        crate::stack::trigger::discard_batch(s, t, discarder, None, cards)?;
    }
    if s.shares_turns() && cleanup_discarder(s, t).is_some() {
        s.ask(Pending::Discard(0));
        return Ok(());
    }
    finish_cleanup(s, t, sink)
}

/// Removes the damage marked on permanents, but for those whose own ability says that damage
/// isn't removed from them during cleanup steps. The abilities are read before the effects that
/// last until end of turn end, since both happen at once (see [CR 514.2]): "the following actions happen
/// simultaneously". Out of line: only a game with such a card comes here.
///
/// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
#[cold]
#[inline(never)]
fn clear_damage_not_kept<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let kept = (s.battlefield().iter().copied())
        .filter(|&slot| rule_change::own_rule_holds(s, t, slot, RuleKind::KeepsDamage))
        .collect();
    s.clear_damage_except(kept);
    Ok(())
}

/// The rest of the cleanup step.
///
/// [CR 514.2](https://yawgatog.com/resources/magic-rules/#R5142): "all damage marked on
/// permanents (including phased-out permanents) is removed and all 'until end of turn' and
/// 'this turn' effects end."
///
/// [CR 514.3a](https://yawgatog.com/resources/magic-rules/#R5143a): "the game checks to see if
/// any state-based actions would be performed and/or any triggered abilities are waiting to
/// be put onto the stack ... If so, ... the active player gets priority." That check runs
/// where every priority check runs, in `next`; `cleanup_check` tells it to end the turn
/// instead when nothing happens.
fn finish_cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::KeepsDamage).is_empty() {
        s.clear_damage();
    } else {
        clear_damage_not_kept(s, t, sink)?;
    }
    if t.can(Capability::BoundDurations) {
        // This turn had no declare attackers step. Who controls each permanent is read before an
        // effect that gave one to another player until end of turn ends.
        s.settle_controllers_turn();
    }
    s.expire(Duration::EndOfTurn);
    if t.can(Capability::WaitsForAddedCombat) {
        // The turn ended before an added combat phase that a rule change waits for.
        s.expire(Duration::AddedCombat);
    }
    if t.can(Capability::EndsWithNextTurnsCombat) {
        // This turn's combat phase was skipped.
        s.expire(Duration::EndOfThisTurnsCombat);
    }
    if t.can(Capability::FollowsTopCard) {
        s.expire(Duration::WhileTopOfLibrary);
    }
    if t.can(Capability::UntilDieRolled) {
        s.expire(Duration::EndOfTurnOrRolled);
    }
    if t.can(Capability::OffersSideboard) {
        s.withdraw_offered()?;
    }
    if !s.delayed().is_empty() {
        crate::stack::delayed_triggers::expire(s, t, Duration::EndOfTurn);
    }
    // A session can stop after the pass or discard that finished cleanup. Its
    // view needs the effects of CR 514.2 to have ended before the next call to `next`.
    layers::refresh(s, t, sink)?;
    // See CR 800.4c: a control-changing effect that ended may leave a permanent to a player
    // who has left the game.
    if s.has_departures() {
        crate::game::leave::exile_orphans(s, t, sink)?;
    }
    if <L::Multiplicity as vellum_kernel::stacks::TokenMultiplicity>::SUPPORTED
        && t.batches()
        && (s.has_stacks() || s.battlefield().len() > 32)
    {
        s.coalesce_tokens(|state, slot| {
            crate::zones::tokens::stack::merge_policy(t, &state.text_values(slot))
        });
    }
    s.set_cleanup_check(true);
    Ok(())
}
