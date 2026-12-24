// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapeshot {1}{R}
//! Sorcery
//!
//! Grapeshot deals 1 damage to any target.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread 36767a8f039d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grapeshot
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::storm(),
    ])
    .card();
