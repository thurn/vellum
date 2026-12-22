// Generated from the card store by `just card header`: notes go below the end marker.
//! Horseshoe Crab {2}{U}
//! Creature — Crab, 1/3
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Phase draft e41cdfa445b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorseshoeCrab
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();
