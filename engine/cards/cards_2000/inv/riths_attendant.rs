// Generated from the card store by `just card header`: notes go below the end marker.
//! Rith's Attendant {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}, Sacrifice this creature: Add {R}{G}{W}.
// End of the generated card header.
// Provisional (unread 40fcf2327f99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RithsAttendant
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Red),
            Term::one(ManaColor::Green),
            Term::one(ManaColor::White),
        ],
    )])
    .card();
