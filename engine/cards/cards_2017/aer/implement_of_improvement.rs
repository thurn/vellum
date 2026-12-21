// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Improvement {1}
//! Artifact
//!
//! {W}, Sacrifice this artifact: You gain 2 life.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Phase draft e47e134ecfbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfImprovement
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
