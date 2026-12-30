// Generated from the card store by `just card header`: notes go below the end marker.
//! Well-Laid Plans {2}{U}
//! Enchantment
//!
//! Prevent all damage that would be dealt to a creature by another creature if they share a color.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Damage that would be dealt to a creature by another creature."
static AMONG_CREATURES: DamageMatch = DamageMatch {
    source: creature(),
    to: Some(Recipients::Permanents(permanents(creature()))),
    combat: None,
};

pub static CARD: CardDef = Printed::WellLaidPlans
    .abilities(&[Ability::replacing(
        &Replacement::prevents_damage_sharing_color(&AMONG_CREATURES),
    )])
    .card();
