// Generated from the card store by `just card header`: notes go below the end marker.
//! Alesha's Vanguard {3}{B}
//! Creature — Orc Warrior, 3/3
//!
//! Dash {2}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 5706cc62bdb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AleshasVanguard
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{2}{B}"))])
    .card();
