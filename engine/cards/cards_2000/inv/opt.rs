// Generated from the card store by `just card header`: notes go below the end marker.
//! Opt {U}
//! Instant
//!
//! Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
//! Draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Opt
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))])
    .card();
