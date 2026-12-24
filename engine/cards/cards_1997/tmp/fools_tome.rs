// Generated from the card store by `just card header`: notes go below the end marker.
//! Fool's Tome {4}
//! Artifact — Book
//!
//! {2}, {T}: Draw a card. Activate only if you have no cards in hand.
// End of the generated card header.
// Provisional (unread e95e97b54fe5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoolsTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(you(), 1))],
    )
    .card();
