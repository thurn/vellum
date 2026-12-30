// Generated from the card store by `just card header`: notes go below the end marker.
//! Underdark Explorer {4}{B}
//! Creature — Lizard Warrior, 5/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, you take the initiative.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderdarkExplorer
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you()))])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
