// Generated from the card store by `just card header`: notes go below the end marker.
//! Potion of Healing {1}{W}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {W}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Phase draft be987744f8a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PotionOfHealing
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
