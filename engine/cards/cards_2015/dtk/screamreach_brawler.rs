// Generated from the card store by `just card header`: notes go below the end marker.
//! Screamreach Brawler {2}{R}
//! Creature — Orc Berserker, 2/3
//!
//! Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread ece9ef575c97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamreachBrawler
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{1}{R}"))])
    .card();
