// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonborn Looter {1}{U}
//! Creature — Dragon Rogue, 1/2
//!
//! {1}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 46022b5ab8cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonbornLooter
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
