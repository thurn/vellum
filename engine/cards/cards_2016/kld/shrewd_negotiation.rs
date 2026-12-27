// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrewd Negotiation {4}{U}
//! Sorcery
//!
//! Exchange control of target artifact you control and target artifact or creature you don't
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrewdNegotiation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
        ])
        .effect(&exchange_control(nth_target(0), nth_target(1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // With one target gone, neither permanent changes controller.
        Scenario::new("Shrewd Negotiation exchanges nothing without both targets")
            .interaction(&[Card::SolRing, Card::LlanowarElves, Card::LightningBolt])
            .hand(P0, &[Card::ShrewdNegotiation])
            .battlefield(
                P0,
                &[
                    Card::SolRing,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::LlanowarElves, Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::ShrewdNegotiation),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Card::LlanowarElves),
                Resolve,
                ME.has(Zone::Graveyard, Card::ShrewdNegotiation, 1),
                ME.controls(Card::SolRing, 1),
                THEM.controls(Card::SolRing, 0),
            ]),
    ];
}
