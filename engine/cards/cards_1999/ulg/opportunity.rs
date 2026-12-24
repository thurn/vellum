// Generated from the card store by `just card header`: notes go below the end marker.
//! Opportunity {4}{U}{U}
//! Instant
//!
//! Target player draws four cards.
// End of the generated card header.
// Provisional (unread 0a67032e7f00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Opportunity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 4))])
    .card();
