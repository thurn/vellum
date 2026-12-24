// Generated from the card store by `just card header`: notes go below the end marker.
//! Taurean Mauler {2}{R}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! Whenever an opponent casts a spell, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaureanMauler
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
