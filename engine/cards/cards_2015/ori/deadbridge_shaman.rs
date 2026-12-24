// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadbridge Shaman {2}{B}
//! Creature — Elf Shaman, 3/1
//!
//! When this creature dies, target opponent discards a card.
// End of the generated card header.
// Provisional (unread 9e6076f38fb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadbridgeShaman
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
