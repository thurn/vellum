// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Leash {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! You can't choose an untapped permanent as this spell's target as you cast it.
//! You control enchanted permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AN_UNTAPPED_PERMANENT: RuleChange =
    RuleChange::cant_target_when_casting(Filter::Not(&Filter::Tapped));

pub static CARD: CardDef = Printed::DreamLeash
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::rule_change(&AN_UNTAPPED_PERMANENT).on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
