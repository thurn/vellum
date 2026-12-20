// Generated from the card store by `just card header`: notes go below the end marker.
//! Rainbow Efreet {3}{U}
//! Creature — Efreet, 3/1
//!
//! Flying
//! {U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't
//! exist. It phases in before you untap during your next untap step.)
// End of the generated card header.
// Phase draft 4558036b9598: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainbowEfreet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}{U}"))).effect(&phase_out(this()))])
    .card();
