// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Dreams {2}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Green creatures have "Cumulative upkeep {1}."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfDreams
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{U}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::cumulative_upkeep(Cost::mana(mana("{1}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
