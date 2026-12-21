// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Wurm {3}{G}{G}
//! Creature — Wurm, 4/4
//!
//! Trample
//! Madness {2}{G} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 74ed200e0c5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrogantWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{G}"))])
    .card();
