// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Filter {1}{G}{G}
//! Sorcery
//!
//! Destroy all enchantments or all nonwhite enchantments.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceFilter
    .abilities(&[Ability::spell().effect(&one_of(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
