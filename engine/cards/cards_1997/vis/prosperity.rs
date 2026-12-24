// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperity {X}{U}
//! Sorcery
//!
//! Each player draws X cards.
// End of the generated card header.
// Provisional (unread 107932aca96a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prosperity
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: each_player(),
        count: Amount::X,
    })])
    .card();
