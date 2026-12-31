// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercenaries {3}{W}
//! Creature — Human Mercenary, 3/3
//!
//! {3}: The next time this creature would deal damage to you this turn, prevent that damage. Any
//! player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mercenaries
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .effect(&prevent_next_time_from(&Filter::OneOf(&Objects::This)))
        .any_player()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
