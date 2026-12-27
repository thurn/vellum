// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Attraction {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, it deals 2 damage to enchanted creature.
//! At the beginning of your upkeep, this Aura deals 4 damage to enchanted creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalAttraction
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::AttachedTo),
            amount: Amount::Fixed(2),
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(Objects::AttachedTo),
                amount: Amount::Fixed(4),
            },
        ),
    ])
    .card();
