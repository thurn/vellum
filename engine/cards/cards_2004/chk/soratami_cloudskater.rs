// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Cloudskater {1}{U}
//! Creature — Moonfolk Rogue, 1/1
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 584d2a8bb266, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiCloudskater
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
