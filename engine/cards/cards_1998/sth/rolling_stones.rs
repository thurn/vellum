// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Stones {1}{W}
//! Enchantment
//!
//! Wall creatures can attack as though they didn't have defender.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollingStones
    .abilities(&[Ability::rule_change(&attack_despite_defender(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wall),
            ]),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
