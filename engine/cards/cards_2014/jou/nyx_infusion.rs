// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx Infusion {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 as long as it's an enchantment. Otherwise, it gets -2/-2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static IS_ENCHANTMENT: Condition =
    Condition::Is(Objects::AttachedTo, Filter::Types(Types::ENCHANTMENT));
static NOT_ENCHANTMENT: Condition = Condition::Not(&IS_ENCHANTMENT);

pub static CARD: CardDef = Printed::NyxInfusion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_ENCHANTMENT),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(NOT_ENCHANTMENT),
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
