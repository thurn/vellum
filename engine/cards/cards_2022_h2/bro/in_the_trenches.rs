// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Trenches {1}{W}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
//! {5}{W}: Exile target nonland permanent you don't control until this enchantment leaves the
//! battlefield. Activate only as a sorcery and only once.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InTheTrenches
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{5}{W}")))
            .activate_only_once()
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
