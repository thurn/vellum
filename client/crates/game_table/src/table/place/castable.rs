//! The cards of a player's graveyard that player may cast or play from there, and the cards of
//! exile the viewer may cast or that are on an opponent's adventure, and the cards of an opponent's
//! hand the viewer may play, which the table shows at the
//! end of their hand row rather than on their pile, as MTG Arena does for both seats. Of the cards left on a graveyard's pile, those a
//! spell or ability on the stack targets lie on top while it is on the stack.

use vellum_protocol::protocol::{ObjectView, Side, ZoneName};

use super::{Zones, side_index};
pub use crate::faces::in_hand_fan;

/// The cards of `side`'s graveyard (or the shared graveyard when `side` is `None`), in the
/// pile's order, split into those the pile shows and those `side`'s hand row shows
/// (`in_hand_fan`). A shared graveyard's playable cards go to the viewer's hand.
///
/// A pile draws only its top cards, so a targeted card is moved to the top of its pile, where
/// both players can read it and the arrow to it ends on its face. Only the top item of the stack
/// draws its arrows, so the target of the item nearest the top of the stack lies highest.
pub(super) fn graveyard_pile<'a>(
    zones: &Zones<'a>,
    side: Option<Side>,
) -> (Vec<&'a ObjectView>, Vec<&'a ObjectView>) {
    let cards = zones.listed(side.map_or(zones.shared_piles[1], |s| zones.piles[side_index(s)][1]));
    let (mut pile, fan): (Vec<_>, Vec<_>) =
        cards.into_iter().partition(|object| !in_hand_fan(object));
    if zones.has_stack() {
        // The sort is stable, so the other cards keep the graveyard's order.
        pile.sort_by_key(|object| zones.targeted_by(object.slot));
    }
    (pile, fan)
}

/// The side whose hand row shows `object`, a card of exile or of an opponent's hand in a hand's
/// fan: the opponent whose adventure it is on, and otherwise the viewer, who may play it.
pub(super) fn borrowed_side(object: &ObjectView) -> Side {
    object.opponent_adventure.unwrap_or(Side::YOU)
}

/// Whether a hand row shows `object` although it lies in exile or in another player's hand.
pub(super) fn is_borrowed(object: &ObjectView) -> bool {
    matches!(object.zone, ZoneName::Exile | ZoneName::Hand) && in_hand_fan(object)
}

/// The known cards of exile and of opponents' hands that `side`'s hand row shows, in arrival
/// order.
pub(super) fn borrowed_fan<'a>(zones: &Zones<'a>, side: Side) -> Vec<&'a ObjectView> {
    let mut cards: Vec<&'a ObjectView> = zones
        .objects()
        .filter(|o| is_borrowed(o) && borrowed_side(o) == side)
        .collect();
    zones.in_arrival_order(&mut cards);
    cards
}
