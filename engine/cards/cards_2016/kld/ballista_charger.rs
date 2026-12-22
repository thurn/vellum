// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballista Charger {5}
//! Artifact — Vehicle, 6/6
//!
//! Whenever this Vehicle attacks, it deals 1 damage to any target.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft f4d2de52f4fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallistaCharger
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::crew(3),
    ])
    .card();
