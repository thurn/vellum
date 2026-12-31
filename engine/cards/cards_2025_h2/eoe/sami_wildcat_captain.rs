// Generated from the card store by `just card header`: notes go below the end marker.
//! Sami, Wildcat Captain {4}{R}{W}
//! Legendary Creature — Human Artificer Rogue, 4/4
//!
//! Double strike, vigilance
//! Spells you cast have affinity for artifacts. (They cost {1} less to cast for each artifact you
//! control.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiWildcatCaptain
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&AFFINITY_FOR_ARTIFACTS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sami, Wildcat Captain lets artifacts help pay for Fearless Halberdier")
                .interaction(&[
                    Card::FearlessHalberdier,
                    Card::ArcaneEncyclopedia,
                    Card::ChromeSteed,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::SamiWildcatCaptain,
                        Card::ChromeSteed,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(
                    P0,
                    &[
                        Card::Mountain,
                        Card::ArcaneEncyclopedia,
                        Card::FearlessHalberdier,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::ArcaneEncyclopedia),
                    Action::PlayLand {
                        player: P0,
                        card: Card::Mountain,
                    },
                    Action::cast(P0, Card::FearlessHalberdier),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Mountain,
                        count: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Mountain,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ArcaneEncyclopedia,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::FearlessHalberdier,
                        count: 1,
                    }),
                ]),
        ];
}
