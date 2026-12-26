// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescuer Sphinx {2}{U}{U}
//! Creature — Sphinx, 3/2
//!
//! Flying
//! As this creature enters, you may return a nonland permanent you control to its owner's hand. If
//! you do, this creature enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RescuerSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::return_as_enters(
        1,
        &Filter::Not(&Filter::Types(Types::LAND)),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHINX: &str = Card::RescuerSphinx;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rescuer Sphinx returns a permanent and enters with a counter")
            .hand(P0, &[SPHINX])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SPHINX),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                ME.counters(SPHINX, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Rescuer Sphinx may return nothing")
            .hand(P0, &[SPHINX])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SPHINX),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Battlefield, Card::GrizzlyBears, 1),
                ME.counters(SPHINX, CounterKind::PlusOne, 0),
            ]),
    ];
}
