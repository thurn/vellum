// Generated from the card store by `just card header`: notes go below the end marker.
//! Karmic Justice {2}{W}
//! Enchantment
//!
//! Whenever a spell or ability an opponent controls destroys a noncreature permanent you control,
//! you may destroy target permanent that opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarmicJustice
    .abilities(&[
        Ability::triggered(&Trigger::destroyed_by_opponent_spell_or_ability(
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .target(&TargetSpec::permanent(Filter::Whose(&Players::ThatPlayer)))
        .effect(&may(Players::You, &destroy(target()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
