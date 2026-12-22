// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Wurm {3}{R}{R}
//! Creature — Wurm, 4/4
//!
//! Trample
//! Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 37d7e2bf48db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{R}"))])
    .card();
