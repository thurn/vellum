// Generated from the card store by `just card header`: notes go below the end marker.
//! Winding Constrictor {B}{G}
//! Creature — Snake, 2/3
//!
//! If one or more counters would be put on an artifact or creature you control, that many plus one
//! of each of those kinds of counters are put on that permanent instead.
//! If you would get one or more counters, you get that many plus one of each of those kinds of
//! counters instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindingConstrictor
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
            None,
            false,
            Rewrite::Plus(1),
        )),
        Ability::replacing(&Replacement {
            replaces: vellum_card::Replaced::Counters {
                objects: &Filter::Not(&Filter::Any),
                kind: None,
                only_effects: false,
                by: None,
                players: Some(Players::You),
            },
            rewrite: Rewrite::Plus(1),
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Winding Constrictors each add an energy counter")
            .battlefield(
                P0,
                &[
                    Card::WindingConstrictor,
                    Card::WindingConstrictor,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::AethertideWhale])
            .interaction(&[Card::AethertideWhale])
            .actions(&[
                ME.casts(Card::AethertideWhale),
                Resolve,
                Resolve,
                ME.player_counters(CounterKind::Energy, 8),
            ]),
        Scenario::new("A permanent entering with a counter gets one more from Winding Constrictor")
            .battlefield(
                P0,
                &[
                    Card::WindingConstrictor,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Prop::Shielded])
            .actions(&[
                ME.casts(Prop::Shielded),
                Resolve,
                ME.counters(Prop::Shielded, CounterKind::Shield, 2),
            ]),
    ];
}
