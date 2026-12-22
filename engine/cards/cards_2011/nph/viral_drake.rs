// Generated from the card store by `just card header`: notes go below the end marker.
//! Viral Drake {3}{U}
//! Creature — Phyrexian Drake, 1/4
//!
//! Flying
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {3}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Phase draft 312ebc774d19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViralDrake
    .keywords(Keywords::FLYING.union(Keywords::INFECT))
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&Effect::Proliferate)])
    .card();
