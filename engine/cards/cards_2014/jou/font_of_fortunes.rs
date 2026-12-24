// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Fortunes {1}{U}
//! Enchantment
//!
//! {1}{U}, Sacrifice this enchantment: Draw two cards.
// End of the generated card header.
// Provisional (unread 80dbdd16c352, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfFortunes
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
