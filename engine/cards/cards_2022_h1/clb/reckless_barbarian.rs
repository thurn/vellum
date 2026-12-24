// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Barbarian {1}{R}
//! Creature — Dragon Barbarian, 2/2
//!
//! Sacrifice this creature: Add {R}{R}.
// End of the generated card header.
// Provisional (unread 149266dbf151, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessBarbarian
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 2),
    )])
    .card();
