// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Wave-Knight {2}{W}{U}
//! Creature — Merfolk Knight, 3/3
//!
//! Whenever you draw a card, put a +1/+1 counter on each other Merfolk and/or Knight you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other Merfolk and/or Knight you control".
const MERFOLK_AND_KNIGHTS: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Merfolk),
        Filter::Subtype(Subtype::Knight),
    ]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::VodalianWaveKnight
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            Objects::Other(&MERFOLK_AND_KNIGHTS),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KNIGHT: &str = Card::VodalianWaveKnight;

    pub const SCENARIOS: &[Scenario] = &[
        // Each is both a Merfolk and a Knight, and gets one counter from the other's trigger
        // and none from its own.
        Scenario::new("A Merfolk Knight gets one counter from each other Wave-Knight")
            .permanents(
                P0,
                &[Permanent::new(KNIGHT).sick(), Permanent::new(KNIGHT).sick()],
            )
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                Resolve,
                Resolve,
                ME.counters(KNIGHT, CounterKind::PlusOne, 1),
            ]),
    ];
}
