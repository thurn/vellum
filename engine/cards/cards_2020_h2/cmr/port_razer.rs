// Generated from the card store by `just card header`: notes go below the end marker.
//! Port Razer {3}{R}{R}
//! Creature — Orc Pirate, 4/4
//!
//! Whenever this creature deals combat damage to a player, untap each creature you control. After
//! this phase, there is an additional combat phase.
//! This creature can't attack a player it has already attacked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortRazer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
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
    .wordings(&[Wording::of(0).says_each()])
    .card();
