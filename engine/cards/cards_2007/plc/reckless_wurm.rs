// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Wurm {3}{R}{R}
//! Creature — Wurm, 4/4
//!
//! Trample
//! Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 37d7e2bf48db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{R}"))])
    .card();
