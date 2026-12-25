// Generated from the card store by `just card header`: notes go below the end marker.
//! Coal Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! {3}, Sacrifice this creature: Add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread cd45f1632e91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalGolem
    .abilities(&[Ability::mana(
        Cost::of(mana("{3}"), &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 3),
    )])
    .card();
