// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavinia of the Tenth {3}{W}{U}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Protection from red
//! When Lavinia enters, detain each nonland permanent your opponents control with mana value 4 or
//! less. (Until your next turn, those permanents can't attack or block and their activated
//! abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaviniaOfTheTenth
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
                mana_value_at_most(4),
            ]))),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
