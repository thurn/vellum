// Generated from the card store by `just card header`: notes go below the end marker.
//! Screamreach Brawler {2}{R}
//! Creature — Orc Berserker, 2/3
//!
//! Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft ece9ef575c97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamreachBrawler
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{1}{R}"))])
    .card();
