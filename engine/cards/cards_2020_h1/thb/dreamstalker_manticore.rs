// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamstalker Manticore {2}{R}
//! Enchantment Creature — Manticore, 4/2
//!
//! Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to
//! any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamstalkerManticore
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
