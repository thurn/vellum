// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Vigor {1}{W}
//! Enchantment
//!
//! {2}{W}, Sacrifice this enchantment: You gain 7 life.
// End of the generated card header.
// Phase draft d58d85842e9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfVigor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 7)),
    ])
    .card();
