// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumano's Blessing {2}{R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! If a creature dealt damage by enchanted creature this turn would die, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature dealt damage this turn by the enchanted creature.
const BURNED: Filter = Filter::All(&[creature(), Filter::DEALT_DAMAGE_BY_HOST]);

pub static CARD: CardDef = Printed::KumanosBlessing
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::dies_to(&BURNED, Zone::Exile)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
