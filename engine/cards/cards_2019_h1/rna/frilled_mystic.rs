// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Mystic {G}{G}{U}{U}
//! Creature — Elf Lizard Wizard, 3/2
//!
//! Flash
//! When this creature enters, you may counter target spell.
// End of the generated card header.
// Provisional (unread 38e2e2b2aae2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledMystic
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::spell())
        .effect(&may(you(), &counter(target())))])
    .card();
