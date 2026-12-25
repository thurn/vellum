// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Vista
//! Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
//! This land enters tapped unless you control two or more basic lands.
// End of the generated card header.
// Provisional (unread a27ef5b5cf2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyVista
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
    ])
    .card();
