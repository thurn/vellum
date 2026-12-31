// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Punishment {3}{B}{B}
//! Sorcery
//!
//! Target player loses life equal to the damage already dealt to that player this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalPunishment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Tally(target_player(), Tally::DamageTaken, Span::ThisTurn),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Final Punishment counts the combat damage Dark Confidant dealt")
            .interaction(&[Card::DarkConfidant])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::DarkConfidant,
                ],
            )
            .hand(P0, &[Card::FinalPunishment])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::DarkConfidant),
                Action::cast(P0, Card::FinalPunishment),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
            ]),
        Scenario::new("Final Punishment counts the damage Shock dealt earlier in the turn")
            .interaction(&[Card::Shock])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::FinalPunishment, Card::Shock])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Shock),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P0, Card::FinalPunishment),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
            ]),
    ];
}
