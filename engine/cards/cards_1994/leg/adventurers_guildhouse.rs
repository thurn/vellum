// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurers' Guildhouse
//! Land
//!
//! Green legendary creatures you control have "bands with other legendary creatures." (Any
//! legendary creatures can attack in a band as long as at least one has "bands with other legendary
//! creatures." Bands are blocked as a group. If at least two legendary creatures you control, one
//! of which has "bands with other legendary creatures," are blocking or being blocked by the same
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurersGuildhouse
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::bands_with_other(&Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
