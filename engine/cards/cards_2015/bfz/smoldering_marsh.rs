// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Marsh
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
//! This land enters tapped unless you control two or more basic lands.
// End of the generated card header.
// Provisional (unread 1ece40982ab1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingMarsh
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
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
