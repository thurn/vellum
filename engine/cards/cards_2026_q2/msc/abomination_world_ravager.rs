// Generated from the card store by `just card header`: notes go below the end marker.
//! Abomination, World Ravager {7}{R}
//! Legendary Creature — Gamma Berserker Villain, 10/10
//!
//! Menace, trample
//! Mayhem {4}{R} (You may cast this card from your graveyard for {4}{R} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbominationWorldRavager
    .keywords(Keywords::MENACE.union(Keywords::TRAMPLE))
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{4}{R}"))])
    .card();
