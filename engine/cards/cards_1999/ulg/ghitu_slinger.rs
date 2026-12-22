// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Slinger {2}{R}
//! Creature — Human Nomad, 2/2
//!
//! Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, it deals 2 damage to any target.
// End of the generated card header.
// Phase draft 2b2b155cde39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituSlinger
    .abilities(&[
        Ability::echo(mana("{2}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
