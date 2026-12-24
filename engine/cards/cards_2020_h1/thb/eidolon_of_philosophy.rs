// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Philosophy {U}
//! Enchantment Creature — Spirit, 1/2
//!
//! {6}{U}, Sacrifice this creature: Draw three cards.
// End of the generated card header.
// Provisional (unread ac134a992b1c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfPhilosophy
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 3)),
    ])
    .card();
