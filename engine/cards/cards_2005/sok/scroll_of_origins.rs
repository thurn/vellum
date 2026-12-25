// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Origins {2}
//! Artifact
//!
//! {2}, {T}: Draw a card if you have seven or more cards in hand.
// End of the generated card header.
// Provisional (unread f3215e86f475, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfOrigins
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&if_then(
            Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &draw(you(), 1),
        )),
    ])
    .card();
