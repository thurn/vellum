// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Myr {2}
//! Artifact Creature — Phyrexian Myr, 1/1
//!
//! When this creature dies, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread dd4ae412302e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousMyr
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
