// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Whip {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, that player may pay {3}. If
//! they don't, this Aura deals 2 damage to that player and you tap that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindWhip
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may_pay(that_player(), mana("{3}")),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[
                    deal_damage_to(that_player(), 2),
                    Effect::Tap(Objects::AttachedTo),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
