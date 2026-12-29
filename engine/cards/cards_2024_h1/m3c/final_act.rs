// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Act {4}{B}{B}
//! Sorcery
//!
//! Choose one or more —
//! • Destroy all creatures.
//! • Destroy all planeswalkers.
//! • Destroy all battles.
//! • Exile all graveyards.
//! • Each opponent loses all counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalAct
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 5),
        &[
            Mode::new(&destroy(permanents(Filter::Types(Types::CREATURE))), &[]),
            Mode::new(
                &destroy(permanents(Filter::Types(Types::PLANESWALKER))),
                &[],
            ),
            Mode::new(&destroy(permanents(Filter::Types(Types::BATTLE))), &[]),
            Mode::new(
                &exile(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                }),
                &[],
            ),
            Mode::new(&lose_all_counters(Players::EachOpponent), &[]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
