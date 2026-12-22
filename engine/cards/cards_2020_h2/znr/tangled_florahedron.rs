// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangled Florahedron {1}{G}
//! Creature — Elemental, 1/1
//!
//! {T}: Add {G}.
//!
//! Tangled Vale
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 12b99d8c36bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TangledFlorahedron,
    PrintedShape::TangledFlorahedron,
    &[
        Printed::TangledFlorahedron
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
        Printed::TangledVale.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
