// Generated from the card store by `just card header`: notes go below the end marker.
//! Traverse Eternity {2}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the greatest mana value among historic permanents you control. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 14673dda68a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraverseEternity
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Greatest(
            Stat::ManaValue,
            &permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Historic,
            ])),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Traverse Eternity counts Sword of Fire and Ice as historic")
                .interaction(&[Card::SwordOfFireAndIce, Card::AcolyteOfBahamut])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::AcolyteOfBahamut,
                        "Barbarian Horde",
                        Card::SwordOfFireAndIce,
                        "Isamaru, Hound of Konda",
                    ],
                )
                .hand(P0, &[Card::TraverseEternity])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &["Barktooth Warbeard"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::TraverseEternity),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 3,
                    }),
                ]),
        ];
}
