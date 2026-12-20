// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Fortunes {1}{U}
//! Enchantment
//!
//! {1}{U}, Sacrifice this enchantment: Draw two cards.
// End of the generated card header.
// Phase draft 80dbdd16c352: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfFortunes
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
