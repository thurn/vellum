// Generated from the card store by `just card header`: notes go below the end marker.
//! Surging Sentinels {2}{W}
//! Creature — Human Soldier, 2/1
//!
//! First strike
//! Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may
//! cast spells with the same name as this spell from among those cards without paying their mana
//! costs. Put the rest on the bottom of your library.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgingSentinels
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::ripple(4)])
    .card();
