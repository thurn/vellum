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
// Provisional (unread 1e8ab97b06ae, rulings, ui): `just set debt` says what is left to settle.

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
