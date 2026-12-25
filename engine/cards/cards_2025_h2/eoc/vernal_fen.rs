// Generated from the card store by `just card header`: notes go below the end marker.
//! Vernal Fen
//! Land — Swamp Forest
//!
//! ({T}: Add {B} or {G}.)
//! This land enters tapped unless you control two or more basic lands.
// End of the generated card header.
// Provisional (unread ce1e4cee0a15, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VernalFen
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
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
