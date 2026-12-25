// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Breath {1}{R}
//! Instant
//!
//! Spawning Breath deals 1 damage to any target. Create a 0/1 colorless Eldrazi Spawn creature
//! token. It has "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 85a985a117b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::SpawningBreath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            create_tokens(you(), &ELDRAZI_SPAWN, 1),
        ]))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
