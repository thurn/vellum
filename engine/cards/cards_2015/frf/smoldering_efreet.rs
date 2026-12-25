// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Efreet {1}{R}
//! Creature — Efreet Monk, 2/2
//!
//! When this creature dies, it deals 2 damage to you.
// End of the generated card header.
// Provisional (unread 014dd10ea95c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingEfreet
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&deal_damage_to(you(), 2))])
    .card();
