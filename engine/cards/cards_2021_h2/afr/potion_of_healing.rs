// Generated from the card store by `just card header`: notes go below the end marker.
//! Potion of Healing {1}{W}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {W}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (unread be987744f8a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PotionOfHealing
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
