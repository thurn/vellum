// Generated from the card store by `just card header`: notes go below the end marker.
//! Risky Shortcut {2}{B}
//! Sorcery
//!
//! Draw two cards. Each player loses 2 life.
// End of the generated card header.
// Provisional (unread 5931ffa72be4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiskyShortcut
    .abilities(
        &[Ability::spell().effect(&sequence(&[draw(you(), 2), lose_life(each_player(), 2)]))],
    )
    .card();
