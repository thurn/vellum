// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Vigor {1}{W}
//! Enchantment
//!
//! {2}{W}, Sacrifice this enchantment: You gain 7 life.
// End of the generated card header.
// Provisional (unread d58d85842e9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfVigor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 7)),
    ])
    .card();
