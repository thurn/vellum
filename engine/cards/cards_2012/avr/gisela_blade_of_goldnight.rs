// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisela, Blade of Goldnight {4}{R}{W}{W}
//! Legendary Creature — Angel, 5/5
//!
//! Flying, first strike
//! If a source would deal damage to an opponent or a permanent an opponent controls, that source
//! deals double that damage to that player or permanent instead.
//! If a source would deal damage to you or a permanent you control, prevent half that damage,
//! rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiselaBladeOfGoldnight
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Both(
                        Players::EachOpponent,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::EachOpponent),
                        },
                    )),
                    combat: None,
                }
            },
            2,
        )),
        Ability::replacing(&Replacement::prevents_half_damage_matching(
            &const {
                DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Both(
                        Players::You,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::You),
                        },
                    )),
                    combat: None,
                }
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Gisela doubles damage dealt to opponents and halves damage dealt to you",
            )
            .interaction(&[
                Card::LightningBolt,
                Card::Shock,
                Card::CorpseTraders,
                Card::DevoutChaplain,
                Card::LlanowarElves,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::GiselaBladeOfGoldnight,
                    Card::DevoutChaplain,
                    Card::CorpseTraders,
                    Card::LlanowarElves,
                ],
            )
            .hand(
                P0,
                &[
                    Card::Shock,
                    Card::LightningBolt,
                    Card::LightningBolt,
                    Card::LightningBolt,
                    Card::LightningBolt,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::AirElemental, Card::EliteVanguard])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Shock),
                Action::choose(P0, DecisionKind::Target, Card::AirElemental),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, Card::LightningBolt),
                Action::choose(P0, DecisionKind::Target, Card::DevoutChaplain),
                Action::cast(P0, Card::LightningBolt),
                Action::choose(P0, DecisionKind::Target, Card::LlanowarElves),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, Card::EliteVanguard),
                Action::answer(P0, DecisionKind::Blocker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::DevoutChaplain,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::LlanowarElves,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::AirElemental,
                    count: 0,
                }),
            ]),
        ];
}
