// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Summit
//! Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
//! This land enters tapped unless you control two or more basic lands.
// End of the generated card header.
// Provisional (unread 40c9aaf68d94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantSummit
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
    ])
    .card();
