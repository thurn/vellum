// Generated from the card store by `just card header`: notes go below the end marker.
//! Disorder {1}{R}
//! Sorcery
//!
//! Disorder deals 2 damage to each white creature and each player who controls a white creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE_CREATURE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]);

/// Each player who controls a white creature, read with each player as "you".
const CONTROLLERS: Players = Players::Who(
    &Players::EachPlayer,
    &exists(&permanents(Filter::All(&[
        creature(),
        Filter::Colors(Colors::WHITE),
        Filter::Whose(&Players::You),
    ]))),
);

pub static CARD: CardDef = Printed::Disorder
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(CONTROLLERS, permanents(WHITE_CREATURE)),
        amount: Amount::Fixed(2),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
