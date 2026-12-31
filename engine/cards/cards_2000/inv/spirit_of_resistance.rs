// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of Resistance {2}{W}
//! Enchantment
//!
//! As long as you control a permanent of each color, prevent all damage that would be dealt to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfResistance
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_to(Players::You)).only_if(
            &Condition::Compare(
                Amount::Distinct(Quality::Color, &permanents(yours())),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
