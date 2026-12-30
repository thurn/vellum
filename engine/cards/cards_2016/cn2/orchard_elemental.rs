// Generated from the card store by `just card header`: notes go below the end marker.
//! Orchard Elemental {5}{G}
//! Creature — Elemental, 2/2
//!
//! Council's dilemma — When this creature enters, starting with you, each player votes for sprout
//! or harvest. Put two +1/+1 counters on this creature for each sprout vote. You gain 3 life for
//! each harvest vote.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrchardElemental
    .abilities(&[when_enters(&Effect::vote(
        &["sprout", "harvest"],
        &sequence(&[
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::Times(2, &Amount::Votes(0)),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Times(3, &Amount::Votes(1)),
            },
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORCHARD: &str = Card::OrchardElemental;

    pub const SCENARIOS: &[Scenario] = &[
        // The counters have nowhere to go, and the life is still gained.
        Scenario::new("votes still resolve after it has left the battlefield")
            .hand(P0, &[ORCHARD])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(ORCHARD),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                Resolve,
                ME.chooses_number(0),
                THEM.chooses_number(1),
                ME.has(Zone::Hand, ORCHARD, 1),
                ME.life(23),
            ]),
    ];
}
