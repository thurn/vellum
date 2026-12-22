// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Cleric {1}{W}
//! Creature — Kor Cleric, 1/3
//!
//! When this creature enters, you gain 2 life.
//!
//! Skyclave Basilica
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 673c2dab389f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SkyclaveCleric,
    PrintedShape::SkyclaveCleric,
    &[
        Printed::SkyclaveCleric.abilities(&[when_enters(&gain_life(you(), 2))]),
        Printed::SkyclaveBasilica.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
