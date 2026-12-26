// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydroid Krasis {X}{G}{U}
//! Creature — Jellyfish Hydra Beast, 0/0
//!
//! When you cast this spell, you gain half X life and draw half X cards. Round down each time.
//! Flying, trample
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HydroidKrasis
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Half {
                        of: &Amount::X,
                        round_up: false,
                    },
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Half {
                        of: &Amount::X,
                        round_up: false,
                    },
                },
            ])),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hydroid Krasis's cast trigger reads the X of its spell")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .hand(P0, &[Card::HydroidKrasis])
                .actions(&[
                    ME.casts(Card::HydroidKrasis),
                    ME.x(5),
                    Resolve,
                    ME.life(22),
                    ME.has_cards(Zone::Hand, 2),
                    Resolve,
                    ME.counters(Card::HydroidKrasis, CounterKind::PlusOne, 5),
                ]),
        ];
}
