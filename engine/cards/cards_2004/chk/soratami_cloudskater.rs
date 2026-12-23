// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Cloudskater {1}{U}
//! Creature — Moonfolk Rogue, 1/1
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 584d2a8bb266: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
