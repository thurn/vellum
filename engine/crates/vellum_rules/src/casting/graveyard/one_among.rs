//! The land of a permission to play one land or cast one spell from among some cards of your own
//! graveyard in each of your turns
//! ([`vellum_card::Ability::play_one_from_graveyard_each_turn_among`]).
//!
//! Its spell is found and its use kept as those of a permission for a spell alone from among some cards
//! are ([`super::permitter`], [`super::marked`]). Playing a land uses the same memo
//! ([`crate::state::Memo::CastFromGraveyard`] with no type), so the two share one
//! use each turn. The use belongs to the permanent, so a second one, or the same card come back as a new object, gives another.
//!
//! Implements: none. A permission to play a card is its parent module's (see CR 601.3).

use vellum_card::Words;

use crate::bitboard::Bitboard;
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

/// The permanents whose unused permission `player` has now, in battlefield order: none outside their
/// own turn.
fn permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = L::Slot> {
    let open = t.can(Capability::MarksGraveyardCasts) && s.turn().active() == player;
    (open.then(|| s.battlefield().iter().copied()))
        .into_iter()
        .flatten()
        .filter(move |&slot| {
            s.controller(slot) == player
                && !s.cast_from_graveyard_this_turn(slot)
                && (s.abilities(t, slot)).any(|(_, a)| a.plays_one_among_graveyard().is_some())
        })
}

/// The permanents whose unused permission lets `player` play the land card in `card`, which is in a
/// graveyard they play cards from as their own.
pub(super) fn land_permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
) -> impl Iterator<Item = L::Slot> {
    let held =
        s.object(card).zone() == Zone::Graveyard && rule_change::plays_as_held(s, t, player, card);
    permitters(s, t, player).filter(move |&slot| {
        held && s.abilities(t, slot).any(|(index, ability)| {
            ability.plays_one_among_graveyard().is_some_and(|among| {
                let words: Words = s.ability_words(t, slot, index);
                among.cards.matches(s, t, card, player, &words)
            })
        })
    })
}

/// The land cards in `player`'s graveyard that a permanent lets them play. The caller asks whether they
/// have a land play left.
pub(super) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if permitters(s, t, player).next().is_none() {
        return Bitboard::EMPTY;
    }
    rule_change::graveyard_to_play(s, t, player).filter(|card| {
        land_face(s, t, card).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, card, Zone::Graveyard, player)
            && land_permitters(s, t, player, card).next().is_some()
    })
}
