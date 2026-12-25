// Generated from the card store by `just card header`: notes go below the end marker.
//! Buried in the Garden {2}{G}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, exile target nonland permanent you don't control until this Aura leaves
//! the battlefield.
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuriedInTheGarden
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
