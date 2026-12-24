// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Grift {U}{U}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Exchange control of two target creatures.
//! + {1} — Exchange control of two target artifacts.
//! + {1} — Exchange control of two target enchantments.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingGrift
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &exchange_control(nth_target(0), nth_target(1)),
            &[TargetSpec::creature(), TargetSpec::creature().distinct()],
        )
        .costed(mana("{2}"), None),
        Mode::new(
            &exchange_control(nth_target(0), nth_target(1)),
            &[
                TargetSpec::permanent(Filter::Types(Types::ARTIFACT)),
                TargetSpec::permanent(Filter::Types(Types::ARTIFACT)).distinct(),
            ],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &exchange_control(nth_target(0), nth_target(1)),
            &[
                TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)),
                TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)).distinct(),
            ],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
