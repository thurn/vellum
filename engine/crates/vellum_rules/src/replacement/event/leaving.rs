//! What a batch of zone changes reads of the objects leaving their zones before they move: the
//! look-back trigger matching of the permanents leaving the battlefield and the cards leaving a
//! graveyard, and the cards of merged or melded permanents that leave together.
//!
//! Implements: none. The trigger module matches look-back triggers (CR 603.10a).

use super::{EventKind, MoveReasons, PreparedMove};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones::piles;
use vellum_card::OneAtATime;

/// Matches the look-back triggers of the batch `moves`, each of which moves for the reason
/// `reasons` gives it, before any of them moves. `by` controls the resolving spell or ability that
/// causes the moves, if one does ([`super::Sink::moved_by`]), and `resolving_for` the one whose
/// instructions are being carried out, whatever moves ([`super::Sink::resolving_for`]).
/// `instead_by` is who controls each replacement effect that exiles one of them
/// ([`super::Sink::exiled_instead_by`]).
#[inline]
pub(super) fn look_back<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
    [by, resolving_for]: [Option<Seat>; 2],
    instead_by: &[(L::Slot, Option<Seat>)],
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::PutIntoExile) {
        exiled(s, t, moves, resolving_for, instead_by)?;
    }
    if let Some(by) = by
        && t.listens_anywhere().hears(EventKind::DestroyedByOpponent)
    {
        for &(slot, from, dest, ..) in moves {
            if from == Zone::Battlefield && dest == Zone::Graveyard {
                trigger::destroyed::match_put_by_opponent(s, t, slot, by)?;
            }
        }
    }
    // The permanents of the batch, each with where it goes and why: a permanent sacrificed is
    // still sacrificed when a replacement effect moves it elsewhere. Read from the moves rather
    // than kept in a queue of their own, which every zone move would fill even in a game where
    // nothing looks back.
    let leaving = OneAtATime(
        moves
            .iter()
            .filter(|&&(_, from, _, _, _)| from == Zone::Battlefield)
            .map(move |&(slot, _, dest, _, _)| (slot, dest, reasons.for_slot(slot))),
    );
    // The cards of the batch leaving a graveyard, each with where it goes, why and how it would
    // enter, which only a game with an ability that triggers on one reads.
    let leaving_graveyards = OneAtATime(
        moves
            .iter()
            .filter(|&&(_, from, _, _, _)| from == Zone::Graveyard)
            .map(|&(slot, _, dest, entry, _)| (slot, dest, reasons.for_slot(slot), entry)),
    );
    // The objects of the batch going to exile, each with the zone it leaves, which only a game
    // with an ability that triggers on cards put into exile reads.
    let exiled = OneAtATime(
        moves
            .iter()
            .filter(|&&(_, _, dest, _, _)| dest == Zone::Exile)
            .map(|&(slot, from, _, _, _)| (slot, from)),
    );
    trigger::match_look_back(s, t, leaving, leaving_graveyards, &exiled)
}

/// Matches the triggers that ask who exiles the objects of `moves`, in a game that has one that
/// listens for an exile ([`look_back`]).
#[cold]
#[inline(never)]
fn exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    resolving_for: Option<Seat>,
    instead_by: &[(L::Slot, Option<Seat>)],
) -> Result<(), Full> {
    if let Some(by) = resolving_for {
        let mut cards = Bitboard::EMPTY;
        for &(slot, from, dest, ..) in moves {
            if from == Zone::Library && dest == Zone::Exile {
                cards.insert(slot);
            }
        }
        trigger::match_exiled_from_library(s, t, by, cards)?;
    }
    let exiled = OneAtATime(
        moves
            .iter()
            .filter(|&&(_, _, dest, ..)| dest == Zone::Exile)
            .map(|&(slot, from, ..)| {
                let replaced = instead_by.iter().rev().find(|&&(moved, _)| moved == slot);
                (slot, from, replaced.map_or(resolving_for, |&(_, by)| by))
            }),
    );
    trigger::match_exiled_from_hand_or_by(s, t, &exiled)
}

/// The cards of merged or melded permanents among `moves` going to a graveyard or library,
/// which their owners arrange once the batch has moved ([`piles`]): one AND while no permanent
/// is made of several cards.
#[inline]
pub(super) fn piles<L: Layout>(s: &State<L>, moves: &[PreparedMove<L>]) -> Bitboard<L::Slot> {
    if !s.has_piles() {
        return Bitboard::EMPTY;
    }
    piles::leaving(
        s,
        moves
            .iter()
            .map(|&(slot, from, dest, _, _)| (slot, from, dest)),
    )
}

/// Unattaches each Aura attached to the card in `slot`, which is leaving a graveyard, as
/// Animate Dead is attached while its enters ability waits. The object the card becomes is
/// new (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)), so the Aura is
/// attached to nothing, and goes to the graveyard as a state-based action (see CR 704.5m) unless
/// an instruction attaches it again.
#[cold]
#[inline(never)]
pub(super) fn unattach_from<L: Layout>(s: &mut State<L>, slot: L::Slot) {
    for i in 0..s.battlefield().len() {
        let aura = s.battlefield()[i];
        if s.object(aura).attached_to() == Some(slot) {
            let aura = s.permanent_at(aura).expect("an Aura on the battlefield");
            crate::actions::attach::unattach(s, aura);
        }
    }
}
