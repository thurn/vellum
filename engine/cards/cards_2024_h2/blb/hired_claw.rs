// Generated from the card store by `just card header`: notes go below the end marker.
//! Hired Claw {R}
//! Creature — Lizard Mercenary, 1/2
//!
//! Whenever you attack with one or more Lizards, this creature deals 1 damage to target opponent.
//! {1}{R}: Put a +1/+1 counter on this creature. Activate only if an opponent lost life this turn
//! and only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiredClaw
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Lizard),
            Declared::at_least(1),
        ))
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1)),
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .only_if(&Condition::LostLifeThisTurn(Players::EachOpponent))
            .once_each_turn(),
    ])
    .card();
