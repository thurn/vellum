// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Philosophy {U}
//! Enchantment Creature — Spirit, 1/2
//!
//! {6}{U}, Sacrifice this creature: Draw three cards.
// End of the generated card header.
// Phase draft ac134a992b1c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfPhilosophy
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 3)),
    ])
    .card();
