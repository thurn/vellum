// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Witsniper {U}
//! Creature — Merfolk Rogue, 1/1
//!
//! When this creature enters, target player mills a card.
// End of the generated card header.
// Provisional (unread 825ab18c0bbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowWitsniper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1))])
    .card();
