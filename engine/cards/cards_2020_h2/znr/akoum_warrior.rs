// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Warrior {5}{R}
//! Creature — Minotaur Warrior, 4/5
//!
//! Trample
//!
//! Akoum Teeth
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 1e8ab97b06ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AkoumWarrior,
    PrintedShape::AkoumWarrior,
    &[
        Printed::AkoumWarrior.keywords(Keywords::TRAMPLE),
        Printed::AkoumTeeth.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
