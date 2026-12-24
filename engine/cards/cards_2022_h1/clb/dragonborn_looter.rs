// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonborn Looter {1}{U}
//! Creature — Dragon Rogue, 1/2
//!
//! {1}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 46022b5ab8cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonbornLooter
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
