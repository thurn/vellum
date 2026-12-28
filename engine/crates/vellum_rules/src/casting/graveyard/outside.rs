//! Cards from outside the game that a permanent lets its controller play, one on each of their turns,
//! as "Once during each of your turns, you may play a permanent card you own from outside the game or
//! from your graveyard." says
//! ([`vellum_card::Ability::play_from_graveyard_or_outside_each_turn`]).
//!
//! The card from outside the game and the card from the graveyard share one use each turn, so the use
//! is kept in the same memo ([`Memo::CastFromGraveyard`]) and the graveyard's half is the parent
//! module's. While the permission is unused on its controller's turn, each card that it accepts has an
//! object ([`State::offer_sideboard`]), which [`offer`] makes before a player decides at priority. The
//! permission is read of the permanents each time, as every static ability is, so nothing is stored
//! on the cards. It is used as the card begins to be played, whatever becomes of the card.
//!
//! What is asked of a card is asked of the face that would be cast or played (see CR 601.3e), as it
//! is of a card in a graveyard.
//!
//! Implements: none. A permission to play a card is the casting module's (see CR 601.3).

use vellum_card::{Ability, Face, FaceIx, Filter, Types, Words};
use vellum_kernel::filter::matches_cast_face;

use crate::bitboard::Bitboard;
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Memo, Pending, State, Zone};
use crate::table::{Capability, GameTable};

/// The permanents whose unused permission lets `player` play a card from outside the game now, in
/// battlefield order, each with the ability and the words its filter is read with. None outside the
/// player's own turn.
fn permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Vec<(L::Slot, &'static Ability, Words)> {
    if s.turn().active() != player {
        return Vec::new();
    }
    (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player && !s.cast_from_graveyard_this_turn(slot))
        .filter_map(|slot| {
            let (index, ability) =
                (s.abilities(t, slot)).find(|(_, ability)| ability.plays_from_outside())?;
            Some((slot, ability, s.ability_words(t, slot, index)))
        })
        .collect()
}

/// Whether `ability`, a permission of `player`'s, lets them play a card as `face`: as a land, or as
/// a spell that its filter accepts.
fn accepts(ability: &Ability, words: &Words, player: Seat, face: &Face) -> bool {
    face.types.intersects(Types::LAND)
        || (ability.graveyard_cast())
            .is_some_and(|spells: &Filter| matches_cast_face(spells, face, player, words, 0))
}

/// Gives the cards outside the game that the active player may play under such a permission their
/// objects, or takes back the objects of the cards that nobody may play any more. It acts only where a
/// player is about to get priority: while something else is asked, a card being played may still be
/// outside the game. A player whose decisions another player makes is offered none, since the other
/// player can't look at those cards (see CR 724.4).
///
/// # Errors
///
/// Returns [`Full`] when no slot is free for a card.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast or played as"
)]
pub(crate) fn offer<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if !matches!(s.pending(), Pending::None) || !s.triggers().is_empty() {
        return Ok(());
    }
    let player = s.turn().active();
    let permitters = if s.decider(player) == player {
        permitters(s, t, player)
    } else {
        Vec::new()
    };
    if permitters.is_empty() {
        return s.withdraw_offered();
    }
    let playable = |card: L::Card| {
        let def = t.def(card);
        def.face_ixs().map(|ix| def.face(ix)).any(|face| {
            (face.playable() || face.types.intersects(Types::LAND))
                && (permitters.iter())
                    .any(|(_, ability, words)| accepts(ability, words, player, face))
        })
    };
    s.offer_from_sideboard(t, player, &playable)?;
    Ok(())
}

/// The cards outside the game among which such a permission may let `player` cast one now. Which faces
/// of them it accepts is checked as each is offered ([`permits`]). One test in a game with no such
/// permission.
#[inline]
pub(in crate::casting) fn sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if t.can(Capability::OffersEachTurn) {
        offered(s, t, player)
    } else {
        Bitboard::EMPTY
    }
}

#[cold]
#[inline(never)]
fn offered<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if permitters(s, t, player).is_empty() {
        Bitboard::EMPTY
    } else {
        s.offered_sideboard(player)
    }
}

/// Whether such a permission lets `player` cast a card outside the game as `face`.
#[cold]
#[inline(never)]
pub(in crate::casting) fn permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> bool {
    (permitters(s, t, player).iter())
        .any(|(_, ability, words)| accepts(ability, words, player, face))
}

/// The land cards outside the game that such a permission lets `player` play now. The caller asks
/// whether they have a land play left.
pub(super) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    sources(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, Zone::Outside, player)
    })
}

/// Uses the permission of the first permanent that lets `player` play the card in `slot`, still
/// outside the game, as `face`.
///
/// # Errors
///
/// Returns [`Full`] when the memo store has no room.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast or played (see CR 709.3b)"
)]
pub(in crate::casting) fn use_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<(), Full> {
    let face = s.copiable(slot).turned(t, face).face(t);
    let used = (permitters(s, t, player).into_iter())
        .find(|(_, ability, words)| accepts(ability, words, player, face));
    let Some((permitter, ability, _)) = used else {
        return Ok(());
    };
    if cfg!(debug_assertions) {
        crate::coverage::hit(ability);
    }
    s.remember(permitter, Memo::CastFromGraveyard(None))
}
