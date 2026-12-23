// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Islanders {3}{R}
//! Creature — Spider Horror Citizen, 4/3
//!
//! Mayhem {1}{R} (You may cast this card from your graveyard for {1}{R} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderIslanders
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{1}{R}"))])
    .card();
