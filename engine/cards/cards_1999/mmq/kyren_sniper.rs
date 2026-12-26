// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyren Sniper {2}{R}
//! Creature — Goblin, 1/1
//!
//! At the beginning of your upkeep, you may have this creature deal 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 0ec96575e05f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyrenSniper
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&may(you(), &deal_damage_to_any_target(1))),
    ])
    .card();
