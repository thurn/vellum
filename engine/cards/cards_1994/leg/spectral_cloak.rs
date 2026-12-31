// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Cloak {U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has shroud as long as it's untapped. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralCloak
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::AttachedTo,
                Filter::Tapped,
            ))),
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
