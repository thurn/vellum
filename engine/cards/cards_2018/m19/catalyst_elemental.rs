// Generated from the card store by `just card header`: notes go below the end marker.
//! Catalyst Elemental {2}{R}
//! Creature — Elemental, 2/2
//!
//! Sacrifice this creature: Add {R}{R}.
// End of the generated card header.
// Provisional (unread a5f896bf1b55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatalystElemental
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 2),
    )])
    .card();
