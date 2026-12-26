//! A card's replacement of its own discard by an opponent's spell or ability: "If a spell or
//! ability an opponent controls causes you to discard this card, put it onto the battlefield
//! instead of putting it into your graveyard" ([`vellum_card::Replaced::DiscardedByOpponent`]).
//!
//! The ability works in the hand, so the move reads the face of each card it discards, in a game
//! with such a card ([`ReplacementKind::Discard`]). Who causes a discard is
//! [`Sink::discard_by`]: the discard instructions name the controller of the spell or ability
//! that is resolving, and a cost of casting or activating and the cleanup step name nobody. The
//! card is still discarded (see CR 701.9a), so its discard is counted, and is matched here with
//! the abilities that trigger on one, since the move itself is matched as an entry.
//!
//! Implements: none. Finds the discarded card's own replacement for the zone-change pipeline.

use vellum_kernel::event::MatchedEvent;

use super::event::{Reason, ReplacementKind, Sink};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Whether a move for `reason` is a discard, in a game with a card whose own ability may put it
/// onto the battlefield instead: for every other move a test of its reason, and for a discard one
/// AND.
#[inline]
pub(super) fn may_replace(t: &GameTable, reason: Reason) -> bool {
    matches!(reason, Reason::Discard | Reason::RandomDiscard) && in_game(t)
}

/// Whether the game has a card whose own ability may put it onto the battlefield as it is
/// discarded: one AND.
#[inline]
pub(crate) fn in_game(t: &GameTable) -> bool {
    t.replaces_any().replaces(ReplacementKind::Discard)
}

/// Whether the card in `slot`, being discarded from `from` to `to`, goes to the battlefield
/// instead: an opponent of its owner controls the spell or ability that causes the discard, and
/// its face has the ability. It is applied before the other replacements of the move, as its
/// owner may choose (see CR 616.1): an effect that would exile a card instead of putting it into
/// a graveyard then no longer applies. One that can't enter the battlefield from a hand is put
/// into the graveyard.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the abilities of its printed face"
)]
pub(super) fn onto_battlefield<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    slot: L::Slot,
    from: Zone,
    to: Zone,
) -> bool {
    let (Some(by), Some(owner)) = (sink.discard_by, s.object(slot).owner()) else {
        return false;
    };
    if from != Zone::Hand || to != Zone::Graveyard || !s.opponents_of(owner).contains(by) {
        return false;
    }
    let face = s.copiable(slot).face(t);
    let Some(ability) = (face.abilities.iter()).find(|a| a.replaces_opposing_discard()) else {
        return false;
    };
    let face = s.object(slot).face();
    if rule_change::prohibits_entry_move(s, t, slot, from, None, face) {
        return false;
    }
    crate::coverage::hit(ability);
    true
}

/// Matches the abilities that trigger on a discard for each card of `moves`, given as its slot,
/// where it was and where it went, that was discarded onto the battlefield. The
/// replacement changes where the card goes, not that its owner discarded it.
#[cold]
#[inline(never)]
pub(super) fn trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: impl Iterator<Item = (L::Slot, Zone, Zone, L::Multiplicity)>,
) -> Result<(), Full> {
    for (slot, from, dest, multiplicity) in moves {
        if from == Zone::Hand && dest == Zone::Battlefield {
            let object = s.object_ref(slot);
            let discarded = MatchedEvent::Discard {
                object,
                multiplicity,
            };
            trigger::match_built(s, t, &discarded)?;
        }
    }
    Ok(())
}

/// Matches the abilities that trigger as a spell or ability an opponent controls causes its
/// controller to discard a card ([`vellum_card::TriggerEvent::DiscardedByOpponent`]), for each card
/// of `moves`, given as its slot and where it was. `by` controls that spell or ability. The
/// discarder is the card's owner, or in a game whose players share a graveyard its entry of
/// `putters`, since a card there has no owner.
#[cold]
#[inline(never)]
pub(super) fn by_opponent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: Seat,
    moves: impl Iterator<Item = (L::Slot, Zone)>,
    putters: Option<&[(L::Slot, Seat)]>,
) -> Result<(), Full> {
    for (slot, from) in moves {
        // One exiled instead still has its owner, and is in no graveyard to have been put into.
        let put_by = putters.and_then(|putters| putters.iter().find(|&&(put, _)| put == slot));
        let discarder = put_by.map_or_else(|| s.object(slot).owner(), |&(_, by)| Some(by));
        if let Some(discarder) = discarder
            && from == Zone::Hand
            && s.opponents_of(discarder).contains(by)
        {
            let object = s.object_ref(slot);
            trigger::match_built(
                s,
                t,
                &MatchedEvent::DiscardedByOpponent { object, discarder },
            )?;
        }
    }
    Ok(())
}
