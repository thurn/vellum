// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Chains {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Cumulative upkeep {1}." (At the beginning of its controller's upkeep,
//! that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for
//! each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaChains
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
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
