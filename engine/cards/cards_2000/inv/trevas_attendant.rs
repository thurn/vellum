// Generated from the card store by `just card header`: notes go below the end marker.
//! Treva's Attendant {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}, Sacrifice this creature: Add {G}{W}{U}.
// End of the generated card header.
// Provisional (unread ac85d83bb651, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrevasAttendant
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Green),
            Term::one(ManaColor::White),
            Term::one(ManaColor::Blue),
        ],
    )])
    .card();
