// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadhorde Butcher {B}{R}
//! Creature — Zombie Warrior, 1/1
//!
//! Haste
//! Whenever this creature deals combat damage to a player or planeswalker, put a +1/+1 counter on
//! this creature.
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 4728d9d86b9f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DreadhordeButcher
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
