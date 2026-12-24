// Generated from the card store by `just card header`: notes go below the end marker.
//! Pierce Strider {4}
//! Artifact Creature — Phyrexian Construct, 3/3
//!
//! When this creature enters, target opponent loses 3 life.
// End of the generated card header.
// Provisional (unread 9cfaa4d50d7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PierceStrider
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 3))])
    .card();
