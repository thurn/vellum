// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Goblinoids {4}{R}
//! Creature — Goblin Berserker Villain, 5/4
//!
//! Haste
//! Mayhem {2}{R} (You may cast this card from your graveyard for {2}{R} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingGoblinoids
    .keywords(Keywords::HASTE)
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{2}{R}"))])
    .card();
