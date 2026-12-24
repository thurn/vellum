// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Rats {1}{B}
//! Creature — Rat, 1/1
//!
//! When this creature enters, target opponent discards a card.
// End of the generated card header.
// Provisional (unread 60b7cfb9ffd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousRats
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
