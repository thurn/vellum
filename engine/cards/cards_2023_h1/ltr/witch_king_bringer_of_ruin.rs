// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch-king, Bringer of Ruin {4}{B}{B}
//! Legendary Creature — Wraith Noble, 5/3
//!
//! Flying
//! Whenever Witch-king attacks, defending player sacrifices a creature with the least power among
//! creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with the least power among creatures they control".
const WEAKEST: Filter = Filter::All(&[
    creature(),
    Filter::LeastOfController(Stat::Power, Types::CREATURE),
]);

pub static CARD: CardDef = Printed::WitchKingBringerOfRuin
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sacrifice_chosen(
        defending_player(),
        WEAKEST,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
