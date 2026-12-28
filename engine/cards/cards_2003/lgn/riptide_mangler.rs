// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Mangler {1}{U}
//! Creature — Beast, 0/3
//!
//! {1}{U}: This creature's base power becomes equal to target creature's power. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideMangler
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            this(),
            &[Modification::SetBasePower(&Amount::Power(target()))],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
