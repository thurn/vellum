// Generated from the card store by `just card header`: notes go below the end marker.
//! Oggyar Battle-Seer {3}{U}{R}
//! Creature — Ogre Shaman, 3/4
//!
//! Haste
//! {T}: Scry 1.
// End of the generated card header.
// Phase draft 41acbc349971: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OggyarBattleSeer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&scry(you(), 1))])
    .card();
