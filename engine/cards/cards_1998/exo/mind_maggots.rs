// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Maggots {3}{B}
//! Creature — Insect, 2/2
//!
//! When this creature enters, discard any number of creature cards. For each card discarded this
//! way, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindMaggots
    .abilities(&[when_enters(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), creature()),
            Prompt::new(Purpose::Discard).any_number(),
        ),
        discard_cards(those()),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Times(2, &Amount::ThatMany),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
