//! Playing the cards of an opponent's hand, as "You may play lands and cast spells from that
//! player's hand this turn." lets a player do ([`vellum_card::Governed::PlayFromHandOf`]). A
//! resolved effect says so, and its entry keeps the seat of the opponent it chose, one more than
//! its number. The hand is read as it is now, so a card drawn later counts too. Its cards are
//! played at the time and for the costs that the player's own are, and their abilities, such as
//! cycling, stay their owner's alone (see CR 602.2).
//!
//! Implements: none. Reads a rule change that permits a cast or a land play (see CR 601.3).

use crate::bitboard::Bitboard;
use crate::card::{Castings, ManaCost};
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Zone, ZoneKey};
use crate::table::GameTable;

use super::their_library::{self, chosen, is_spell};

/// The cards of the opponents' hands that an effect lets `player` play. One test in a game with no
/// such card.
#[inline]
fn cards<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::PlayFromHandOf).is_empty() {
        return Bitboard::EMPTY;
    }
    in_hands(s, t, player)
}

/// [`cards`] in a game with such a card. Out of line.
#[cold]
#[inline(never)]
fn in_hands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    chosen(s, t, player, RuleKind::PlayFromHandOf)
        .map(|(_, opponent)| s.zone(ZoneKey::Of(opponent, Zone::Hand)))
        .fold(Bitboard::EMPTY, |all, hand| all | hand)
}

/// Those of the opponents' cards `player` may play that can be cast as a spell.
#[inline]
pub(super) fn spells<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    cards(s, t, player).filter(|slot| is_spell(s, t, slot))
}

/// Those of the opponents' cards `player` may play that are lands, whatever land plays they have
/// left (see CR 305.1).
#[inline]
fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    cards(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, Zone::Hand, player)
    })
}

/// The lands that effects let `player` play from an opponent's hand or the top of an opponent's
/// library. Nothing in a game with no such card.
#[inline]
pub(crate) fn opponents_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    lands(s, t, player) | their_library::lands(s, t, player)
}

/// The cards of opponents' hands that `player` has permission to play, lands and spells alike,
/// whatever the step and whether they could pay. The table shows them with the player's own hand.
#[inline]
pub fn playable_from_their_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    cards(s, t, player).filter(|slot| is_spell(s, t, slot) || land_face(s, t, slot).is_some())
}

/// What the card in `slot`, which `player` may cast from an opponent's hand, would cost them,
/// where it differs from its printed cost.
#[allow(
    clippy::disallowed_methods,
    reason = "the card shows the cost of its face up, the one the client draws"
)]
pub fn cost_from_their_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<ManaCost<u64>> {
    if !cards(s, t, player).contains(slot) {
        return None;
    }
    let face = s.copiable(slot).face(t);
    let printed = face.cost.map_generic(u64::from);
    let cost =
        rule_change::spell_cost(s, t, player, slot, face, Castings::NONE, 0, printed).ok()?;
    (cost != printed).then_some(cost)
}
