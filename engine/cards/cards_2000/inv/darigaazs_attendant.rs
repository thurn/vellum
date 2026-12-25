// Generated from the card store by `just card header`: notes go below the end marker.
//! Darigaaz's Attendant {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}, Sacrifice this creature: Add {B}{R}{G}.
// End of the generated card header.
// Provisional (unread 80b28ce959fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarigaazsAttendant
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Black),
            Term::one(ManaColor::Red),
            Term::one(ManaColor::Green),
        ],
    )])
    .card();
