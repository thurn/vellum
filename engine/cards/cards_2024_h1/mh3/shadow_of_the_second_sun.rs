// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of the Second Sun {4}{U}{U}
//! Enchantment — Aura
//!
//! Enchant player
//! At the beginning of each of enchanted player's postcombat main phases, there is an additional
//! beginning phase after this phase. (The end step happens after the added untap, upkeep, and draw
//! steps.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfTheSecondSun
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::Enchanted)).effect(
            &Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Beginning],
                only: None,
            }),
        ),
    ])
    .card();
