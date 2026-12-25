// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromar's Attendant {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}, Sacrifice this creature: Add {W}{U}{B}.
// End of the generated card header.
// Provisional (unread 87bbac33bf0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromarsAttendant
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::White),
            Term::one(ManaColor::Blue),
            Term::one(ManaColor::Black),
        ],
    )])
    .card();
