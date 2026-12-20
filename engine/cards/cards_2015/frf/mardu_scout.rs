// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Scout {R}{R}
//! Creature — Goblin Scout, 3/1
//!
//! Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft fa0a0edbf582: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduScout
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{1}{R}"))])
    .card();
