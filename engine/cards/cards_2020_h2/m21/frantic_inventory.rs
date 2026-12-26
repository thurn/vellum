// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Inventory {1}{U}
//! Instant
//!
//! Draw a card, then draw cards equal to the number of cards named Frantic Inventory in your
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FranticInventory
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Named("Frantic Inventory"),
            )),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
