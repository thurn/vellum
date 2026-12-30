// Generated from the card store by `just card header`: notes go below the end marker.
//! Diseased Vermin {2}{B}
//! Creature — Rat, 1/1
//!
//! Whenever this creature deals combat damage to a player, put an infection counter on it.
//! At the beginning of your upkeep, this creature deals X damage to target opponent previously
//! dealt damage by it, where X is the number of infection counters on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiseasedVermin
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::Infection,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Player,
                Filter::Whose(&Players::DealtDamageByThis),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Counters(Objects::This, CounterKind::Infection),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
