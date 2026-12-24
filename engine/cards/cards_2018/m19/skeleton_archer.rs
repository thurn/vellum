// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Archer {3}{B}
//! Creature — Skeleton Archer, 3/3
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 6d41bf620214, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletonArcher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
