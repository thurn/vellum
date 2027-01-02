// Generated from the card store by `just card header`: notes go below the end marker.
//! Rock Jockey {2}{R}
//! Creature — Goblin, 3/3
//!
//! You can't cast Rock Jockey if you've played a land this turn.
//! You can't play lands if this creature was cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockJockey
    .cast_only_if(&Condition::Not(&Condition::PlayedLandThisTurn))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::PlayLands,
        when: When::Never,
    })
    .only_if(&Condition::WAS_CAST_THIS_TURN)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOCKEY: &str = Card::RockJockey;

    /// Three Mountains to cast Rock Jockey with, and a fourth in hand.
    const fn ready(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[JOCKEY, Card::Mountain])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Passing is all that is left to do: the Mountain can't be played until a later turn.
        ready("Rock Jockey stops land plays in the turn it was cast").actions(&[
            ME.casts(JOCKEY),
            Resolve,
            ME.controls(JOCKEY, 1),
            ME.deciding(DecisionKind::Priority, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(Card::Mountain),
            ME.controls(Card::Mountain, 4),
        ]),
        // With four Mountains, only Hill Giant can be cast: that and passing are the two choices.
        ready("Rock Jockey can't be cast after a land was played")
            .interaction(&[Card::HillGiant])
            .hand(P0, &[JOCKEY, Card::Mountain, Card::HillGiant])
            .actions(&[
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 4),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        // A Rock Jockey spell taken from an opponent was still cast this turn, so its new
        // controller can't play a land until a later turn.
        Scenario::new("Rock Jockey taken as a spell still stops land plays that turn")
            .interaction(&[Card::Aethersnatch, Card::VedalkenOrrery])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(
                P1,
                &[
                    Card::VedalkenOrrery,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Aethersnatch, Card::Mountain])
            .hand(P1, &[JOCKEY])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.passes(),
                THEM.casts(JOCKEY),
                ME.casts(Card::Aethersnatch),
                Resolve,
                Resolve,
                ME.controls(JOCKEY, 1),
                ME.deciding(DecisionKind::Priority, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
        // An opponent's Rock Jockey cast on P0's turn does not stop P0 from playing a land.
        Scenario::new("An opponent's Rock Jockey does not stop P0 from playing a land")
            .interaction(&[Card::VedalkenOrrery])
            .battlefield(
                P1,
                &[
                    Card::VedalkenOrrery,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Mountain])
            .hand(P1, &[JOCKEY])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.passes(),
                THEM.casts(JOCKEY),
                THEM.controls(JOCKEY, 1),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
    ];
}
