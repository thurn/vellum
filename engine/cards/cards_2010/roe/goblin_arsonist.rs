// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Arsonist {R}
//! Creature — Goblin Shaman, 1/1
//!
//! When this creature dies, you may have it deal 1 damage to any target.
// End of the generated card header.
// Provisional (unread 6bf32e95ee7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinArsonist
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&may(you(), &deal_damage_to_any_target(1)))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
