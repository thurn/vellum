// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Regisaur {2}{R}{G}
//! Creature — Dinosaur, 4/4
//!
//! Whenever this creature attacks, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 1e2e2abb5959, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingRegisaur
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
