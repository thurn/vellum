// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Revolt {2}{R}{R}
//! Enchantment
//!
//! Revolt — As long as a permanent left the battlefield under your control this turn, if a source
//! you control would deal noncombat damage to an opponent or a permanent an opponent controls, it
//! deals that much damage plus 2 instead.
//! Whenever you get one or more {E}, this enchantment deals that much damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AetherRevolt
    .abilities(&[
        Ability::replacing(&damage_plus(
            &DamageMatch {
                source: yours(),
                to: Some(Recipients::Both(
                    Players::EachOpponent,
                    permanents(Filter::Whose(&Players::EachOpponent)),
                )),
                combat: Some(false),
            },
            2,
        ))
        .only_if(&Condition::PermanentLeftBattlefield(Players::You))
        .revolt(),
        Ability::triggered(&Trigger::gets_counters(Players::You, CounterKind::Energy))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();
