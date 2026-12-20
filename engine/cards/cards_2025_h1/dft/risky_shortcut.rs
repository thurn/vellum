// Generated from the card store by `just card header`: notes go below the end marker.
//! Risky Shortcut {2}{B}
//! Sorcery
//!
//! Draw two cards. Each player loses 2 life.
// End of the generated card header.
// Phase draft 5931ffa72be4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiskyShortcut
    .abilities(
        &[Ability::spell().effect(&sequence(&[draw(you(), 2), lose_life(each_player(), 2)]))],
    )
    .card();
