// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, Tag Team Tough {4}{R}{R}
//! Legendary Creature — Mutant Ninja Turtle, 5/6
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever Raphael deals combat damage to a player for the first time each turn, untap all
//! attacking creatures. After this combat phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphaelTagTeamTough
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .first_time_each_turn()
            .effect(&sequence(&[
                Effect::Untap(permanents(Filter::All(&[creature(), Filter::Attacking]))),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
    ])
    .card();
