// Generated from the card store by `just card header`: notes go below the end marker.
//! Kes, Evolving Telepath {4}{U}
//! Legendary Creature — Ocampa Advisor, 2/6
//!
//! At the beginning of your end step, put a time counter on Kes, then draw X cards, where X is the
//! number of time counters on her. Then if she has nine or more time counters on her, sacrifice
//! her.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KesEvolvingTelepath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Time, 1),
                Effect::Draw {
                    player: you(),
                    count: Amount::Counters(Objects::This, CounterKind::Time),
                },
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Time),
                        Comparison::AtLeast,
                        Amount::Fixed(9),
                    ),
                    &sacrifice(this()),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::StopThen])
        .refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::It),
            (4, Reference::It),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The eighth counter keeps her: she is sacrificed only at nine or more.
        Scenario::new("survives her eighth time counter")
            .permanents(
                P0,
                &[Permanent::new(Card::KesEvolvingTelepath)
                    .counters(CounterKind::Time, 7)
                    .sick()],
            )
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has_cards(Zone::Hand, 8),
                ME.controls(Card::KesEvolvingTelepath, 1),
            ]),
    ];
}
