// Generated from the card store by `just card header`: notes go below the end marker.
//! Alesha's Vanguard {3}{B}
//! Creature — Orc Warrior, 3/3
//!
//! Dash {2}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread 5706cc62bdb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AleshasVanguard
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{2}{B}"))])
    .card();
