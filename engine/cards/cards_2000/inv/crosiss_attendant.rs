// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosis's Attendant {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}, Sacrifice this creature: Add {U}{B}{R}.
// End of the generated card header.
// Provisional (unread 6b34d6989892, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosissAttendant
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Blue),
            Term::one(ManaColor::Black),
            Term::one(ManaColor::Red),
        ],
    )])
    .card();
