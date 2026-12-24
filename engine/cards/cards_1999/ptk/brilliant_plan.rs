// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Plan {4}{U}
//! Sorcery
//!
//! Draw three cards.
// End of the generated card header.
// Provisional (unread 6b23d09b64f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantPlan
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
