// Generated from the card store by `just card header`: notes go below the end marker.
//! Instant Ramen {2}
//! Artifact — Food
//!
//! Flash
//! When this artifact enters, draw a card.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstantRamen
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
