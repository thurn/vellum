// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Spring {X}{U}{U}
//! Sorcery
//!
//! Draw X cards.
// End of the generated card header.
// Provisional (unread 0e290abfa7d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSpring
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
