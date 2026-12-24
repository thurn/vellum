// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Serra {2}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying, vigilance
//! Echo {2}{W}{W} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread a65dd5b00121, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfSerra
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::echo(mana("{2}{W}{W}"))])
    .card();
