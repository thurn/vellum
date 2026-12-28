//! The permission to play a land and cast a spell from among some cards of every graveyard in each of
//! your turns ([`vellum_card::Ability::play_from_graveyards_each_turn_among`]).
//!
//! Its spell is found and its use kept as those of a permission for only some cards of your own
//! graveyard are ([`super::permitter`], [`super::marked`]). The land has a use of its own, kept as the
//! land of a permission for each permanent type is ([`Memo::CastFromGraveyard`] with the land type), so
//! that playing one leaves the other. Both belong to the permanent, so a second one, or the same card
//! come back as a new object, gives them again.
//!
//! Implements: none. A permission to play a card is its parent module's (see CR 601.3).

use vellum_card::Words;

use super::each_type::land_number;
use crate::bitboard::Bitboard;
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Memo, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// Whether the card in `slot` is in a graveyard whose cards `player` does not play as their own, so that
/// only a permission for every graveyard reaches it.
pub(super) fn is_foreign<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    s.object(slot).zone() == Zone::Graveyard && !rule_change::plays_as_held(s, t, player, slot)
}

/// The cards of every graveyard.
pub(super) fn every_graveyard<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    (s.zone_owners(Zone::Graveyard).in_seat_order()).fold(Bitboard::EMPTY, |cards, seat| {
        cards | s.zone(ZoneKey::Of(seat, Zone::Graveyard))
    })
}

/// The permanents that give `player` the permission now: those they control with the ability, in
/// battlefield order, and none outside their own turn.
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
                && (s.abilities(t, slot)).any(|(_, a)| a.plays_among_graveyards().is_some())
        })
}

/// Whether a permanent still lets `player` cast a spell from among the cards of every graveyard.
pub(super) fn spell_open<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    permitters(s, t, player).any(|slot| !s.cast_from_graveyard_this_turn(slot))
}

/// The permanent whose unused permission for a land lets `player` play the card in `card`, if one does.
fn land_permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
) -> Option<L::Slot> {
    let land = land_number()?;
    permitters(s, t, player).find(|&slot| {
        !s.graveyard_type_used(slot, land)
            && s.abilities(t, slot).any(|(index, ability)| {
                ability.plays_among_graveyards().is_some_and(|among| {
                    let words: Words = s.ability_words(t, slot, index);
                    among.cards.matches(s, t, card, player, &words)
                })
            })
    })
}

/// The land cards in graveyards that a permanent lets `player` play. The caller asks whether they have a
/// land play left.
pub(super) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if permitters(s, t, player).next().is_none() {
        return Bitboard::EMPTY;
    }
    every_graveyard(s).filter(|card| {
        land_face(s, t, card).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, card, Zone::Graveyard, player)
            && land_permitter(s, t, player, card).is_some()
    })
}

/// Uses the permission for a land, for the one in `card` that `player` plays from a graveyard. Says
/// whether one lets them play it.
pub(super) fn play_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
) -> Result<bool, Full> {
    let Some(permitter) = land_permitter(s, t, player, card) else {
        return Ok(false);
    };
    #[cfg(debug_assertions)]
    if let Some((_, ability)) =
        (s.abilities(t, permitter)).find(|(_, a)| a.plays_among_graveyards().is_some())
    {
        crate::coverage::hit(ability);
    }
    s.remember(permitter, Memo::CastFromGraveyard(land_number()))?;
    Ok(true)
}
