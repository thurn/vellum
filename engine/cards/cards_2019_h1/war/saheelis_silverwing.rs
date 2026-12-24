// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli's Silverwing {4}
//! Artifact Creature — Drake, 2/3
//!
//! Flying
//! When this creature enters, look at the top card of target opponent's library.
// End of the generated card header.
// Provisional (unread 987a2c8338d9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheelisSilverwing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), top_of_library(&target_player(), 1)))])
    .card();
