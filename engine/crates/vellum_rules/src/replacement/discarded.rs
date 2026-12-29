//! A card's replacement of its own discard by an opponent's spell or ability: "If a spell or
//! ability an opponent controls causes you to discard this card, put it onto the battlefield
//! instead of putting it into your graveyard" ([`vellum_card::Replaced::DiscardedByOpponent`]).
//! And a permanent's replacement of its controller's discards that an opponent causes, "you may
//! reveal that card and put it on top of your library instead of putting it anywhere else"
//! ([`vellum_card::Replaced::ControllerDiscardsByOpponent`]).
//!
//! The first ability works in the hand, so the move reads the face of each card it discards, in a game
//! with such a card ([`ReplacementKind::Discard`]). Who causes a discard is
//! [`Sink::moved_by`]: the discard instructions name the controller of the spell or ability
//! that is resolving, and a cost of casting or activating and the cleanup step name nobody. The
//! card is still discarded (see CR 701.9a), so its discard is counted, and is matched here with
//! the abilities that trigger on one, since the move itself is matched as an entry.
//!
//! Implements: none. Finds the replacements of a discard for the zone-change pipeline.

use vellum_card::{Ability, Place, Prompt, Purpose, Replaced, Replacement, Rewrite};
use vellum_kernel::event::MatchedEvent;

use super::Move;
use super::event::{Reason, ReplacementKind, Sink};
use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::stack::trigger;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Whether a move for `reason` is a discard, in a game with a card that may change where a
/// discarded card goes: for every other move a test of its reason, and for a discard one
/// AND.
#[inline]
pub(super) fn may_replace(t: &GameTable, reason: Reason) -> bool {
    matches!(reason, Reason::Discard | Reason::RandomDiscard) && in_game(t)
}

/// Whether the game has a card that may change where a card goes that an opponent's spell or
/// ability has a player discard: one AND.
#[inline]
pub(crate) fn in_game(t: &GameTable) -> bool {
    t.replaces_any().replaces(ReplacementKind::Discard)
}

/// The player who discards the card in `slot` as it moves from `from` to `to`, if an opponent of
/// theirs controls the spell or ability that causes it ([`Sink::moved_by`]).
fn opposed<L: Layout>(
    s: &State<L>,
    sink: &Sink<L>,
    slot: L::Slot,
    from: Zone,
    to: Zone,
) -> Option<Seat> {
    let (by, owner) = (sink.moved_by?, s.object(slot).owner()?);
    (from == Zone::Hand && to == Zone::Graveyard && s.opponents_of(owner).contains(by))
        .then_some(owner)
}

/// Whether the player who discards the card in `slot`, from `from` to `to`, puts it on top of
/// their library instead: a permanent they control lets them, an opponent controls the spell or
/// ability that causes the discard, and they choose to. The card is still hidden from the other
/// players when they are asked, and is revealed only on a yes ([`super::event`]).
///
/// It is asked before the other replacements of the discard, the card's madness and its own among
/// them, because it applies wherever they would put the card, and none of them applies to a card
/// that goes to a library. So every order of the effects that the player may choose (see
/// CR 616.1) has the result of asking first. Several such permanents ask once, since a yes to any
/// of them does the same.
#[cold]
#[inline(never)]
pub(super) fn onto_library_top<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    from: Zone,
    to: Zone,
) -> Result<bool, Full> {
    let now = s.replacing();
    if !now.is_some_and(|now| now.replaces(ReplacementKind::Discard)) || s.object(slot).is_token() {
        return Ok(false);
    }
    let Some(player) = opposed(s, sink, slot, from, to) else {
        return Ok(false);
    };
    let pick = |permanent, _: &Ability, r: &Replacement| {
        let lets = r.replaces == Replaced::ControllerDiscardsByOpponent
            && r.rewrite == Rewrite::MayRevealToLibraryTop;
        (lets && s.controller(permanent) == player).then_some(())
    };
    let found = super::replacements(s, t, ReplacementKind::Discard, pick).next();
    let Some((_, _, ability, ())) = found else {
        return Ok(false);
    };
    crate::coverage::hit(ability);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::Move).places(Place::Top, Place::Graveyard);
    let question = Decision::options(player, DecisionKind::YesNo, options, prompt)
        .about(Bitboard::single(slot));
    let answer = super::answer(s, sink, &question)?;
    Ok(question.candidates.option(answer) == Some(Opt::Yes))
}

/// Sends the card that `proposal` discards to the battlefield instead, with the counters its
/// ability says: an opponent of its owner controls the spell or ability that causes the discard,
/// and its face has the ability. Any other proposal is left as it is. It is applied before the other
/// replacements of the move, as its owner may choose (see CR 616.1): an effect that would exile a
/// card instead of putting it into a graveyard then no longer applies. One that can't enter the
/// battlefield from a hand is put into the graveyard.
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
    proposal: &mut Move<L>,
) -> Result<(), Full> {
    let Move { slot, from, to, .. } = *proposal;
    if opposed(s, sink, slot, from, to).is_none() {
        return Ok(());
    }
    let face = s.copiable(slot).face(t);
    let Some((ability, replacement)) = (face.abilities.iter())
        .filter(|a| a.replaces_opposing_discard())
        .find_map(|a| Some((a, a.replacement()?)))
    else {
        return Ok(());
    };
    let face = s.object(slot).face();
    if rule_change::prohibits_entry_move(s, t, slot, from, None, face) {
        return Ok(());
    }
    crate::coverage::hit(ability);
    proposal.to = Zone::Battlefield;
    // "With two +1/+1 counters on it": the permanent enters with them, so an effect that changes how
    // many counters are put on a permanent changes them too (see CR 122.6).
    if let Rewrite::ToZoneWithCounters(_, kind, n) = replacement.rewrite {
        (proposal.entry).enters_with(kind, L::Count::from(n))?;
    }
    Ok(())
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
