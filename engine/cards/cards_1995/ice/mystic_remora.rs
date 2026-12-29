// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Remora {U}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever an opponent casts a noncreature spell, you may draw a card unless that player pays {4}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticRemora
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature())).effect(
            &unless_pays(&may(you(), &draw(you(), 1)), that_player(), mana("{4}")),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
