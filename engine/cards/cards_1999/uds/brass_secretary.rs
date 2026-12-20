// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Secretary {3}
//! Artifact Creature — Construct, 2/1
//!
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 38faa044350b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassSecretary
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
