// Generated from the card store by `just card header`: notes go below the end marker.
//! Dedicated Martyr {W}
//! Creature — Human Cleric, 1/1
//!
//! {W}, Sacrifice this creature: You gain 3 life.
// End of the generated card header.
// Provisional (unread ed2436be24d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DedicatedMartyr
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
