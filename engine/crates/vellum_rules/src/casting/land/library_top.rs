//! Lands played from the top of a library under a permission for one land or spell each turn
//! ([`Governed::PlayFromLibraryTopOnceEachTurn`]). Playing a land uses the permission as casting a
//! spell does ([`crate::casting::legal`]), so the two share its one use.
//!
//! Implements: none. A permission to play a card is the casting module's (see CR 601.3).

use vellum_card::{FaceIx, Governed};

use super::face::{accepts, land_faces};
use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{AbilityKey, RuleKind, State, Zone};
use crate::table::GameTable;

/// The permanent whose unused permission lets `player` play the card in `slot`, on top of their
/// library, with its land face `face`, and the key its use is kept under. One with a linked ability
/// that triggers on the play comes first.
fn permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<(L::Slot, AbilityKey<L>)> {
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    let mut first = None;
    for id in in_force.iter() {
        if let Governed::PlayFromLibraryTopOnceEachTurn { cards } = t.rule(id).what
            && accepts(s, t, player, slot, face, cards)
        {
            for unused in rule_change::unused_library_makers(s, t, player, id) {
                if trigger::triggers_this_way(s, t, unused.0) {
                    return Some(unused);
                }
                first = first.or(Some(unused));
            }
        }
    }
    first
}

/// The top card of `player`'s library, if such a permission lets them play it as a land, with
/// `face` or otherwise with any land face. The caller asks whether they have a land play left.
#[cold]
#[inline(never)]
pub(crate) fn lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<FaceIx>,
) -> Bitboard<L::Slot> {
    let Some(top) = s.library_cards_from_top(player).next() else {
        return Bitboard::EMPTY;
    };
    let playable = (land_faces(s, t, top).into_iter().flatten())
        .filter(|&ix| face.is_none_or(|face| face == ix))
        .any(|ix| permitter(s, t, player, top, ix).is_some());
    if playable && !rule_change::prohibits_land_from_zone(s, t, top, Zone::Library, player) {
        Bitboard::single(top)
    } else {
        Bitboard::EMPTY
    }
}

/// Uses such a permission for the land in `slot`, which `player` is about to play from the top of a
/// library with its face `face`, and has the abilities linked to it trigger (see CR 603.11). An
/// effect that lets them play the card is used first, and a permanent that lets them play any number
/// of lands from there before one with no such ability.
#[cold]
#[inline(never)]
pub(super) fn use_for<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::CastFromLibraryTop).is_empty()
        || s.library_cards_from_top(player).next() != Some(slot)
    {
        return Ok(());
    }
    let Some((maker, ability)) = permitter(s, t, player, slot, face) else {
        return Ok(());
    };
    // An effect that lets them play the card is used before these, as it is for a spell.
    let by_effect = super::permitted_lands(s, t, player).contains(slot)
        || crate::casting::their_library_lands(s, t, player).contains(slot);
    let freely = super::rule_lands(s, t, player, Some(face)).contains(slot);
    if by_effect || freely && !trigger::triggers_this_way(s, t, maker) {
        return Ok(());
    }
    s.mark_ability_used(maker, ability)?;
    trigger::played_this_way(s, t, player, maker, s.object_ref(slot))
}
