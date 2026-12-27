// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronozoa {3}{U}
//! Creature — Illusion, 3/3
//!
//! Flying
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature dies, if it had no time counters on it, create two tokens that are copies of
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chronozoa
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::Time),
            )))
            .effect(&create_copies_arriving(
                you(),
                Objects::TriggeredOnIn(Zone::Graveyard),
                Amount::Fixed(2),
                None,
                &Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(3).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
