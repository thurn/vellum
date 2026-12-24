// Generated from the card store by `just card header`: notes go below the end marker.
//! Emmessi Tome {4}
//! Artifact — Book
//!
//! {5}, {T}: Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread 9404929f3fa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmmessiTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))],
    )
    .card();
