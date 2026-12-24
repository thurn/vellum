// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Scout {R}{R}
//! Creature — Goblin Scout, 3/1
//!
//! Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread fa0a0edbf582, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduScout
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{1}{R}"))])
    .card();
