// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Identity {2}{U}{U}
//! Enchantment — Aura
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Enchant creature
//! You control enchanted creature.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::GraftedIdentity
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
