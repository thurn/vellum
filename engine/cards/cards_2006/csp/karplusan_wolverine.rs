// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Wolverine {R}
//! Snow Creature — Wolverine Beast, 1/1
//!
//! Whenever this creature becomes blocked, you may have it deal 1 damage to any target.
// End of the generated card header.
// Provisional (unread 239121e48f84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarplusanWolverine
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .target(&TargetSpec::any_target())
        .effect(&may(you(), &deal_damage_to_any_target(1)))])
    .card();
