// Generated from the card store by `just card header`: notes go below the end marker.
//! Jalum Tome {3}
//! Artifact — Book
//!
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread b9506c45fee4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JalumTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
