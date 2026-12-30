// Generated from the card store by `just card header`: notes go below the end marker.
//! Conversion {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
//! All Mountains are Plains.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Conversion
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{W}"))),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::Subtype(Subtype::Mountain)),
                condition: None,
                modifications: &[Modification::SetLandTypes(BasicLandTypes::PLAINS)],
            }),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
