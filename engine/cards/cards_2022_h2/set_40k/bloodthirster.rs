// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodthirster {5}{R}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, untap it. After this phase, there is an
//! additional combat phase.
//! This creature can't attack a player it has already attacked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bloodthirster
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Untap(this()),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CannotRepeatDefender,
            when: When::Never,
        }),
    ])
    .card();
