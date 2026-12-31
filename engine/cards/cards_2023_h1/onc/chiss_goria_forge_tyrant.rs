// Generated from the card store by `just card header`: notes go below the end marker.
//! Chiss-Goria, Forge Tyrant {6}{R}{R}{R}
//! Legendary Creature — Dragon, 5/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying, haste
//! Whenever Chiss-Goria attacks, exile the top five cards of your library. You may cast an artifact
//! spell from among them this turn. If you do, it has affinity for artifacts.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChissGoriaForgeTyrant
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        whenever_attacks(&sequence(&[
            exile(top_of_library(&Players::You, 5)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN
                    .spells(&Filter::Types(Types::ARTIFACT))
                    .once()
                    .with_affinity(&AFFINITY_FOR_ARTIFACTS),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Chiss-Goria's exiled Blightsteel Colossus is cast with affinity")
                .interaction(&[Card::MarbleChalice, Card::BlightsteelColossus])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::MarbleChalice,
                        Card::MarbleChalice,
                        Card::MarbleChalice,
                        Card::MarbleChalice,
                        Card::MarbleChalice,
                        Card::MarbleChalice,
                    ],
                )
                .hand(P0, &[Card::ChissGoriaForgeTyrant])
                .library(
                    P0,
                    &[
                        Card::BlightsteelColossus,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    Action::cast(P0, Card::ChissGoriaForgeTyrant),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::ChissGoriaForgeTyrant),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::BlightsteelColossus),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: None,
                        count: 4,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::BlightsteelColossus,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ChissGoriaForgeTyrant,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Mountain,
                        count: 9,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Mountain,
                        count: 0,
                    }),
                ]),
        ];
}
