// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Skirmisher {1}{B}
//! Creature — Human Warrior, 2/2
//!
//! Dash {2}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread f72ed3dea657, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanSkirmisher
    .abilities(&[Ability::dash()])
    .casting(&[CastingOption::Dash(mana("{2}{B}"))])
    .card();
