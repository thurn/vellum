// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbeam Spellbomb {1}
//! Artifact
//!
//! {W}, Sacrifice this artifact: You gain 5 life.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft c15917cd0b0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbeamSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 5)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
