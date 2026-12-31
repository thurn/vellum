// Generated from the card store by `just card header`: notes go below the end marker.
//! Mountain Titan {2}{B}{R}
//! Creature — Giant, 2/2
//!
//! {1}{R}{R}: Until end of turn, whenever you cast a black spell, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MountainTitan
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}{R}"))).effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)).until(Duration::EndOfTurn),
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
