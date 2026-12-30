// Generated from the card store by `just card header`: notes go below the end marker.
//! Goliath Paladin {4}{W}
//! Creature — Giant Knight, 3/6
//!
//! Vigilance
//! When this creature enters, you take the initiative.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoliathPaladin
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you()))])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
