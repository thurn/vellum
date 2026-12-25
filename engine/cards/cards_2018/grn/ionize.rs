// Generated from the card store by `just card header`: notes go below the end marker.
//! Ionize {1}{U}{R}
//! Instant
//!
//! Counter target spell. Ionize deals 2 damage to that spell's controller.
// End of the generated card header.
// Provisional (unread 0a391d03a75f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ionize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
